# CAP-14: Proprietary IP Packaging & RAM Enclave Sealing (`.nbpack`) — Instruction Set & Benefits

**Capability ID**: `CAP-14` (`cap_14_proprietary_ip_packaging_and_ram_enclave_sealing_nbpack`)  
**Minimum Commercial Tier**: **Business** or **Enterprise** (`allows_sealed_nbpack = true`)

---

## 1. Overview

`CAP-14` enables organizations to compile proprietary layerable plans (`.nb/plan/`) and agent workflows into cryptographically sealed `.nbpack` envelopes and mount them **in-memory only** (`--in-memory-only`) inside a RAM enclave. Plaintext proprietary specifications, internal architecture prompts, and domain rules are never written to developer or contractor disks.

---

## 2. Step-by-Step Instruction Set

### Step 1 — Verify Commercial Tier Entitlement (`Business` or `Enterprise`)

Sealed `.nbpack` compilation is gated by `TierCapabilities::allows_sealed_nbpack`:
- `Free` / `Team`: `allows_sealed_nbpack = false` (CLI returns Access Denied)
- `Business` / `Enterprise`: `allows_sealed_nbpack = true`

```bash
# Confirm active .nblic license tier and provision a Business+ bundle
.nb/bin/percipience commercial package --tier business --tenant tenant_acme --target cli-binary
```

### Step 2 — Pack & Seal a Layerable Plan into `.nbpack`

Validate the plan DAG first, then seal the target plan into a `.nbpack` artifact:

```bash
# 1. Validate plan DAG parity and dependencies
python3 .nb/plan/scripts/validate_dag.py

# 2. Compile and seal the plan layer into a .nbpack envelope
.nb/bin/percipience layer pack \
  --plan domain_proprietary_core \
  --output dist/domain_proprietary_core.nbpack

# Or pack a standalone plan distribution
.nb/bin/percipience pack --plan .nb/plan/l1/domain_proprietary_core
```

### Step 3 — Mount & Apply Sealed Plans in RAM Enclave (`--in-memory-only`)

Distribute `domain_proprietary_core.nbpack` to authorized workspaces or CI runners and mount it directly in RAM without writing plaintext plan markdown to disk:

```bash
.nb/bin/percipience layer apply \
  --pack dist/domain_proprietary_core.nbpack \
  --in-memory-only
```

### Step 4 — Verify Gatekeeper & Merkle Audit Seal

After applying or executing against a mounted `.nbpack`, run the 7-stage gatekeeper to seal a SHA-256 Merkle block:

```bash
.nb/bin/percipience gate
.nb/bin/percipience audit
```

---

## 3. Benefits of Sealed `.nbpack` Plans

1. **Zero Plaintext Disk Egress**: Proprietary plan specifications, domain invariants, and internal architecture prompts stay encrypted on disk and are decrypted only inside volatile RAM (`--in-memory-only`).
2. **Safe Contractor & Multi-Org Distribution**: Share executable plan layers with external teams or CI/CD runners without exposing raw `.nb/plan/` markdown source.
3. **Deterministic Tier & License Enforcement**: `Free` and `Team` tiers are cryptographically blocked from exporting or sealing `.nbpack` IP bundles.
4. **Tamper-Evident Merkle Provenance**: Every mounted `.nbpack` execution is recorded in `.nb/context/ledger/context_ledger.yaml` with SHA-256 Merkle chaining.
5. **Composable DAG Layering**: Sealed plans participate in the same `master` → `l1` → `l2` topological DAG resolution as local workspace plans.
