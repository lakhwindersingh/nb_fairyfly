<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Developer Guides</span>
</div>

# Percipience Docker Local Testing Harness Guide

> **Location:** [`workplace/infra/docker/`](/workplace/infra/docker/)  
> **Compose Manifest:** [`workplace/infra/docker/docker-compose.yml`](/workplace/infra/docker/docker-compose.yml)  
> **Control Script:** [`workplace/infra/docker/docker-test.sh`](/workplace/infra/docker/docker-test.sh)  

---

## 1. Overview & Architectural Motivation

To guarantee hermetic test execution and prevent host environment pollution across macOS, Linux, and Windows, Percipience provides a containerized multi-service testing harness.

The Docker topology isolates the core execution components:
1. **SaaS Portal Service (`percipience-portal`)**: Serves the 16-tab governance, fleet monitor, and observability portal on port 3000.
2. **Tree-Sitter Daemon Service (`percipience-tree-sitter-daemon`)**: High-performance HTTP daemon microservice on port 8585 performing multi-language AST extraction and skeletonization.
3. **Hermetic Test Runner (`percipience-test-runner`)**: Ephemeral test execution container that mounts the repository and runs unit tests, integration tests, and the 7-stage PR Gatekeeper.
4. **Fleet Agent Runners (`percipience-fleet-agent-1` & `2`)**: Background daemon containers simulating distributed developer workstations and CI runners transmitting live heartbeats, task progress, and token savings.

```mermaid
flowchart TD
  subgraph Host["Host Machine / CI Runner"]
    CLI["docker-test.sh Control Script"]
  end

  subgraph DockerNet["Docker Bridge Network: percipience-net"]
    Portal["percipience-portal<br/>(Port 3000: HTTP Portal & REST APIs)"]
    Daemon["percipience-tree-sitter-daemon<br/>(Port 8585: AST Microservice)"]
    Runner["percipience-test-runner<br/>(Ephemeral Test & Gate Execution)"]
    FleetAgents["percipience-fleet-agent-1 & 2<br/>(Simulated Workstation Nodes)"]
  end

  CLI --> Portal
  CLI --> Daemon
  CLI --> Runner
  Runner -->|HTTP AST queries| Daemon
  Runner -->|HTTP Health & API tests| Portal
  FleetAgents -->|Heartbeats & Telemetry| Portal
```

---

## 2. Container Topology & Components

### 2.1. SaaS Portal (`Dockerfile.portal`)
- **Base Image:** `python:3.11-slim`
- **Exposed Port:** `3000`
- **Command:** `python3 workplace/portal/server.py`
- **Health Check:** `curl -f http://localhost:3000/api/health || exit 1`
- **Function:** Serves dashboard UI and fleet ingestion endpoints (`/api/fleet/heartbeat`, `/api/fleet/telemetry`, `/api/fleet/machines`, `/api/fleet/finops-rollup`, `/api/fleet/simulate`).

### 2.2. Tree-Sitter AST Daemon (`Dockerfile.tree_sitter_daemon`)
- **Base Image:** `python:3.11-slim`
- **Exposed Port:** `8585`
- **Command:** `python3 .nb/platform/tree_sitter_daemon.py --port 8585`
- **Function:** Provides AST parsing, complexity scoring, and function skeletonization for Python, TypeScript, Go, Rust, and Kotlin with sub-10ms response times.
- **Endpoints:**
  - `GET /health`: Daemon status and loaded grammar engines.
  - `POST /parse`: Receives source code and language identifier; returns pruned AST skeletons and symbol tables.

### 2.3. Fleet Runner Agents (`percipience-fleet-agent-1 & 2`)
- **Base Image:** `percipience/portal:latest`
- **Command:** `python3 .nb/bin/percipience-agent --portal http://portal:3000 --simulate --interval 4`
- **Function:** Simulates real-time developer workstations and CI runners actively performing AST pruning, fuzzing, and contract verification while transmitting periodic heartbeats and token savings to the portal.

### 2.4. Hermetic Test Runner (`Dockerfile.test_runner`)
- **Base Image:** `python:3.11-slim`
- **Environment:** Pre-installed dependencies, test utilities, and verification tools.
- **Function:** Runs isolated test suites and gatekeeper verification without requiring local Python environments or pip packages on the developer host.

---

## 3. CLI Commands Reference (`docker-test.sh`)

The executable harness script [`workplace/infra/docker/docker-test.sh`](/workplace/infra/docker/docker-test.sh) automates all container lifecycle operations:

```bash
# Check Docker engine availability and current container status
./workplace/infra/docker/docker-test.sh status

# Start portal & tree-sitter daemon detached and wait for healthy state
./workplace/infra/docker/docker-test.sh up

# Start portal, daemon, and simulated fleet runner containers (Swarm mode)
./workplace/infra/docker/docker-test.sh fleet-up

# Display live machine fleet, FinOps rollup, and active tasks from running portal
./workplace/infra/docker/docker-test.sh fleet-status

# Trigger an immediate activity burst (+50k tokens & milestone advancement)
./workplace/infra/docker/docker-test.sh simulate-pulse

# Run unit and integration tests inside the hermetic test runner
./workplace/infra/docker/docker-test.sh test

# Run fleet telemetry & FinOps rollup test suite
./workplace/infra/docker/docker-test.sh test-fleet

# Run portal-specific integration tests against the live portal container
./workplace/infra/docker/docker-test.sh test-portal

# Execute the complete 7-stage CI/CD Gatekeeper inside the container
./workplace/infra/docker/docker-test.sh gate

# Tail logs across running containers
./workplace/infra/docker/docker-test.sh logs

# Stop and remove all containers and network interfaces cleanly
./workplace/infra/docker/docker-test.sh down
```

---

## 4. Continuous Integration Integration

To run the containerized harness in GitHub Actions:

```yaml
name: Hermetic Docker CI Gate
on: [push, pull_request]

jobs:
  docker-gatekeeper:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Build and Start Containers
        run: ./workplace/infra/docker/docker-test.sh up
      - name: Run Hermetic Test Suite
        run: ./workplace/infra/docker/docker-test.sh test
      - name: Run Fleet Test Suite
        run: ./workplace/infra/docker/docker-test.sh test-fleet
      - name: Run 7-Stage Gatekeeper
        run: ./workplace/infra/docker/docker-test.sh gate
      - name: Teardown Containers
        if: always()
        run: ./workplace/infra/docker/docker-test.sh down
```
