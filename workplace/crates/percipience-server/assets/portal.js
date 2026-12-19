(() => {
  const SHELL = document.getElementById("app-shell");
  const THEME_SELECT = document.getElementById("theme-select");
  const BREADCRUMB = document.getElementById("surface-breadcrumb");
  const DRAWER = document.getElementById("inspector-drawer");
  const CMD_DIALOG = document.getElementById("cmd-dialog");
  const ZEN_EXIT_FAB = document.getElementById("zen-exit-fab");

  const SURFACE_TITLES = {
    showcase: "Product Showcase",
    workspace: "Local Workspace Portal (a)",
    "control-center": "Enterprise Control Center (b)",
    onboarding: "SaaS Onboarding & Licensing (c)",
    capabilities: "Capabilities Matrix",
    comparison: "Multi-Agentic Code Generation Report",
    "compliance-docs": "Capability Compliance & Disclaimers",
    governance: "Admin & Governance Console",
    operations: "Operations & FinOps Workspace",
  };

  const channel =
    typeof BroadcastChannel !== "undefined"
      ? new BroadcastChannel("percipience_portal_sync")
      : null;

  let rafPending = false;
  const scheduleRender = (fn) => {
    if (rafPending) return;
    rafPending = true;
    requestAnimationFrame(() => {
      rafPending = false;
      fn();
    });
  };

  function setTheme(theme, broadcast = true) {
    document.documentElement.setAttribute("data-theme", theme);
    THEME_SELECT.value = theme;
    try {
      localStorage.setItem("percipience.theme", theme);
    } catch (_) {}
    if (broadcast && channel) {
      channel.postMessage({ type: "theme", theme });
    }
  }

  function setSurface(surface, broadcast = true) {
    SHELL.setAttribute("data-surface", surface);
    BREADCRUMB.textContent = SURFACE_TITLES[surface] || surface;
    document.querySelectorAll("[data-nav-surface]").forEach((btn) => {
      btn.setAttribute(
        "aria-current",
        btn.getAttribute("data-nav-surface") === surface ? "page" : "false"
      );
    });
    document.querySelectorAll("[data-surface-panel]").forEach((panel) => {
      panel.hidden = panel.getAttribute("data-surface-panel") !== surface;
    });
    if (broadcast && channel) {
      channel.postMessage({ type: "surface", surface });
    }
  }

  function cycleSidebar() {
    const order = ["expanded", "rail", "hidden"];
    const curr = SHELL.getAttribute("data-sidebar") || "expanded";
    const next = order[(order.indexOf(curr) + 1) % order.length];
    SHELL.setAttribute("data-sidebar", next);
    try {
      localStorage.setItem("percipience.sidebar", next);
    } catch (_) {}
  }

  function toggleZen(force) {
    const curr = SHELL.getAttribute("data-zen") === "true";
    const next = typeof force === "boolean" ? force : !curr;
    SHELL.setAttribute("data-zen", String(next));
    ZEN_EXIT_FAB.hidden = !next;
  }

  function toggleInspector(force) {
    const next = typeof force === "boolean" ? force : DRAWER.hidden;
    DRAWER.hidden = !next;
  }

  // WAI-ARIA 1.2 Tabbed Workspace (Rule of 3, preserves DOM state via `hidden`)
  function initTabs() {
    document.querySelectorAll('[role="tablist"]').forEach((tablist) => {
      const tabs = Array.from(tablist.querySelectorAll('[role="tab"]'));
      const activate = (tab) => {
        tabs.forEach((t) => {
          const selected = t === tab;
          t.setAttribute("aria-selected", String(selected));
          const panelId = t.getAttribute("aria-controls");
          const panel = panelId ? document.getElementById(panelId) : null;
          if (panel) panel.hidden = !selected;
        });
      };

      tabs.forEach((tab, idx) => {
        tab.addEventListener("click", () => activate(tab));
        tab.addEventListener("keydown", (e) => {
          let nextIdx = null;
          if (e.key === "ArrowRight") nextIdx = (idx + 1) % tabs.length;
          else if (e.key === "ArrowLeft") nextIdx = (idx - 1 + tabs.length) % tabs.length;
          else if (e.key === "Home") nextIdx = 0;
          else if (e.key === "End") nextIdx = tabs.length - 1;
          if (nextIdx !== null) {
            e.preventDefault();
            tabs[nextIdx].focus();
            activate(tabs[nextIdx]);
          }
        });
      });
    });
  }

  async function fetchJson(url, opts = {}) {
    let token = "";
    try {
      token = sessionStorage.getItem("percipience.bearer") || "";
    } catch (_) {}
    const headers = { ...(opts.headers || {}) };
    if (token && !headers["Authorization"]) {
      headers["Authorization"] = `Bearer ${token}`;
    }
    const res = await fetch(url, { ...opts, headers });
    if (!res.ok) throw new Error(`${url} -> ${res.status}`);
    return res.json();
  }

  function renderOverview(data) {
    document.getElementById("sidebar-health-badge").textContent = `Engine: ${data.status} (v${data.version})`;
    document.getElementById("kpi-plans").textContent = `${data.plan_count} plans`;
    document.getElementById("kpi-plans-badge").textContent = data.headers_uniform
      ? "Headers Uniform"
      : "Headers Need Attention";
    document.getElementById("kpi-plans-badge").className =
      "badge " + (data.headers_uniform ? "badge-gain" : "badge-warn");

    document.getElementById("kpi-tokens").textContent = `${data.token_savings_pct.toFixed(1)}%`;
    document.getElementById("kpi-tokens-badge").textContent = `Net $${data.net_savings_usd.toFixed(2)}`;

    document.getElementById("kpi-parity").textContent = data.parity_score.toFixed(3);
    document.getElementById("kpi-parity-badge").textContent = data.parity_status;

    document.getElementById("kpi-merkle").textContent = `${data.merkle_blocks} blocks`;
    document.getElementById("kpi-merkle-badge").textContent = data.rulesync_clean
      ? `Rulesync Clean (${data.rulesync_artifacts})`
      : "Rulesync Drift";

    document.getElementById("inspector-json").textContent = JSON.stringify(data, null, 2);
  }

  function renderTiers(data) {
    const tbody = document.getElementById("tiers-tbody");
    tbody.innerHTML = (data.tiers || [])
      .map(
        (t) => `
      <tr>
        <td><strong>${t.name}</strong></td>
        <td class="tabular-nums">${t.tier}</td>
        <td class="tabular-nums">${t.seats}</td>
        <td class="tabular-nums">$${Number(t.price_usd).toLocaleString()}</td>
        <td><span class="badge ${t.allows_custom_agents ? "badge-gain" : "badge-warn"}">${t.allows_custom_agents ? "YES" : "NO"}</span></td>
        <td><span class="badge ${t.allows_sealed_nbpack ? "badge-gain" : "badge-warn"}">${t.allows_sealed_nbpack ? "YES" : "NO"}</span></td>
        <td><span class="badge ${t.allows_multi_cloud ? "badge-gain" : "badge-warn"}">${t.allows_multi_cloud ? "YES" : "NO"}</span></td>
      </tr>`
      )
      .join("");
  }

  function renderDag(dag, audit) {
    const badge = document.getElementById("dag-header-status");
    badge.textContent = audit.uniform
      ? `Uniform (${audit.total_plans}/${audit.total_plans})`
      : `Non-Uniform (${audit.non_uniform_plans} issues)`;
    badge.className = "badge " + (audit.uniform ? "badge-gain" : "badge-loss");

    const nodes = Object.values(dag.nodes || {}).sort((a, b) => a.layer - b.layer);
    document.getElementById("dag-tbody").innerHTML = nodes.length
      ? nodes
          .map(
            (n) => `
      <tr>
        <td class="tabular-nums"><strong>${n.plan_id}</strong></td>
        <td class="tabular-nums">L${n.layer}</td>
        <td><span class="badge ${n.status === "implemented" ? "badge-gain" : "badge-warn"}">${n.status}</span></td>
        <td class="tabular-nums">${(n.predecessors || []).join(", ") || "—"}</td>
        <td class="tabular-nums">${(n.successors || []).join(", ") || "—"}</td>
      </tr>`
          )
          .join("")
      : '<tr><td colspan="5">Container mode: no local .nb/plan directory mounted.</td></tr>';
  }

  function renderOperations(tokens, parity, merkle, workflows) {
    document.getElementById("finops-grid").innerHTML = [
      ["Total Events", Number(tokens.total_events || 0).toLocaleString()],
      ["Uncompressed Tokens", Number(tokens.total_uncompressed_tokens || 0).toLocaleString()],
      ["Pruned Tokens", Number(tokens.total_pruned_tokens || 0).toLocaleString()],
      ["Tokens Saved", Number(tokens.total_tokens_saved || 0).toLocaleString()],
      ["Average Reduction", `${Number(tokens.average_reduction_pct || 0).toFixed(2)}%`],
      ["Net Savings (USD)", `$${Number(tokens.total_net_savings_usd || 0).toFixed(2)}`],
    ]
      .map(
        ([k, v]) => `
      <div class="card">
        <div class="kpi-label">${k}</div>
        <div class="kpi-value tabular-nums">${v}</div>
      </div>`
      )
      .join("");

    const vecs = parity.vectors || {};
    document.getElementById("parity-grid").innerHTML = Object.entries(vecs)
      .map(
        ([k, v]) => `
      <div class="card">
        <div class="kpi-label">${k.replace(/_/g, " ")}</div>
        <div class="kpi-value tabular-nums">${Number(v).toFixed(3)}</div>
      </div>`
      )
      .join("");

    document.getElementById("merkle-detail").textContent = JSON.stringify(
      { merkle, workflows: workflows.workflows || [] },
      null,
      2
    );
  }

  let cachedCapabilities = [];

  function escapeHtml(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function renderCapabilitiesGrid() {
    const q = (document.getElementById("cap-search").value || "").toLowerCase().trim();
    const cat = document.getElementById("cap-category").value || "all";
    const filtered = cachedCapabilities.filter((c) => {
      if (cat !== "all" && c.category_slug !== cat) return false;
      if (!q) return true;
      return (
        (c.code || "").toLowerCase().includes(q) ||
        (c.title || "").toLowerCase().includes(q) ||
        (c.description || "").toLowerCase().includes(q) ||
        (c.cli || "").toLowerCase().includes(q)
      );
    });
    document.getElementById("capabilities-grid").innerHTML = filtered
      .map(
        (c) => `
      <article class="card">
        <div style="display:flex; justify-content:space-between; align-items:center; gap:8px;">
          <span class="badge badge-accent">${escapeHtml(c.code)}</span>
          <span class="badge badge-gain">${escapeHtml(c.category)}</span>
        </div>
        <h3 style="margin:0; font-size:15px;">${escapeHtml(c.title)}</h3>
        <p style="margin:0; color:var(--text-secondary); font-size:13px;">${escapeHtml(c.description)}</p>
        <div style="font-size:12px; color:var(--text-muted);" class="tabular-nums">
          <strong>${escapeHtml(c.sla_label || "")}</strong> ${escapeHtml(c.sla_val || "")} · ${escapeHtml(c.stat_val || "")}
        </div>
        <pre class="mono-box" style="margin:0;">${escapeHtml(c.cli || "")}</pre>
      </article>`
      )
      .join("");
  }

  function initCapabilities(capData, compData) {
    cachedCapabilities = capData.capabilities || [];
    const select = document.getElementById("cap-category");
    const seen = new Map();
    cachedCapabilities.forEach((c) => {
      if (c.category_slug && !seen.has(c.category_slug)) {
        seen.set(c.category_slug, c.category);
      }
    });
    select.innerHTML =
      `<option value="all">All Categories (${cachedCapabilities.length})</option>` +
      Array.from(seen.entries())
        .map(([slug, label]) => `<option value="${escapeHtml(slug)}">${escapeHtml(label)}</option>`)
        .join("");
    renderCapabilitiesGrid();

    const rows = [];
    (compData.categories || []).forEach((cat) => {
      (cat.features || []).forEach((f) => {
        rows.push(`
          <tr>
            <td><strong>${escapeHtml(cat.name)}</strong>: ${escapeHtml(f.name)}</td>
            <td><span class="badge badge-gain">${escapeHtml(f.percipience)}</span></td>
            <td>${escapeHtml(f.cursor)}</td>
            <td>${escapeHtml(f.langchain)}</td>
            <td>${escapeHtml(f.phoenix)}</td>
          </tr>`);
      });
    });
    document.getElementById("comparatives-tbody").innerHTML = rows.join("");
  }

  function renderMarkdown(md) {
    const inline = (s) =>
      escapeHtml(s)
        .replace(/`([^`]+)`/g, "<code>$1</code>")
        .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
        .replace(/\*([^*]+)\*/g, "<em>$1</em>");

    const lines = String(md || "").split(/\r?\n/);
    const out = [];
    let i = 0;
    while (i < lines.length) {
      const line = lines[i];
      if (line.trim().startsWith("<div")) {
        while (i < lines.length && !lines[i].includes("</div>")) i++;
        i++;
        continue;
      }
      if (line.trim().startsWith("```")) {
        const code = [];
        i++;
        while (i < lines.length && !lines[i].trim().startsWith("```")) {
          code.push(lines[i]);
          i++;
        }
        out.push(`<pre><code>${escapeHtml(code.join("\n"))}</code></pre>`);
        i++;
        continue;
      }
      if (line.trim().startsWith("|") && i + 1 < lines.length && lines[i + 1].includes("---")) {
        const splitRow = (r) => r.trim().replace(/^\|/, "").replace(/\|$/, "").split("|").map((c) => c.trim());
        const headers = splitRow(line);
        i += 2;
        const bodyRows = [];
        while (i < lines.length && lines[i].trim().startsWith("|")) {
          bodyRows.push(splitRow(lines[i]));
          i++;
        }
        out.push(
          `<div class="table-wrap"><table><thead><tr>${headers.map((h) => `<th>${inline(h)}</th>`).join("")}</tr></thead><tbody>${bodyRows
            .map((r) => `<tr>${r.map((c) => `<td>${inline(c)}</td>`).join("")}</tr>`)
            .join("")}</tbody></table></div>`
        );
        continue;
      }
      if (line.startsWith("# ")) out.push(`<h1>${inline(line.slice(2))}</h1>`);
      else if (line.startsWith("## ")) out.push(`<h2>${inline(line.slice(3))}</h2>`);
      else if (line.startsWith("### ")) out.push(`<h3>${inline(line.slice(4))}</h3>`);
      else if (line.startsWith("> ")) out.push(`<blockquote>${inline(line.slice(2))}</blockquote>`);
      else if (line.trim() === "---") out.push("<hr />");
      else if (line.trim().startsWith("- ")) {
        const items = [];
        while (i < lines.length && lines[i].trim().startsWith("- ")) {
          items.push(`<li>${inline(lines[i].trim().slice(2))}</li>`);
          i++;
        }
        out.push(`<ul>${items.join("")}</ul>`);
        continue;
      } else if (line.trim()) {
        out.push(`<p>${inline(line)}</p>`);
      }
      i++;
    }
    return out.join("\n");
  }

  function isVariantAllowed(spec, active) {
    return spec.split(",").some((v) => {
      const t = v.trim();
      return (
        (t === "local" && active.local) ||
        (t === "control-center" && active.control_center) ||
        (t === "saas" && active.saas)
      );
    });
  }

  function defaultSurfaceForMode(mode) {
    if (mode === "control-center") return "control-center";
    if (mode === "local") return "workspace";
    return "showcase";
  }

  function renderFleetNodes(fleetNodes, emptyMsg = "No fleet heartbeats ingested yet.") {
    const nodes = fleetNodes.nodes || [];
    document.getElementById("fleet-nodes-tbody").innerHTML = nodes.length
      ? nodes
          .map(
            (n) => `<tr>
              <td class="tabular-nums"><strong>${escapeHtml(n.node_id)}</strong></td>
              <td class="tabular-nums">${escapeHtml(n.tenant_id || "default")}</td>
              <td>${escapeHtml(n.hostname)}</td>
              <td><span class="badge badge-gain">${escapeHtml(n.status)}</span></td>
              <td class="tabular-nums">${n.active_worktrees}</td>
              <td class="tabular-nums">${Number(n.total_tokens_saved).toLocaleString()}</td>
              <td class="tabular-nums">${Number(n.merkle_commits || 0).toLocaleString()}</td>
              <td class="tabular-nums">$${Number(n.total_gross_savings_usd).toFixed(4)}</td>
            </tr>`
          )
          .join("")
      : `<tr><td colspan="8">${escapeHtml(emptyMsg)}</td></tr>`;
  }

  let initialSurfaceResolved = false;

  async function refreshAll() {
    try {
      const modeInfo = await fetchJson("/api/portal/mode");
      const active = modeInfo.active_surfaces || {};
      document.querySelectorAll("[data-variant]").forEach((el) => {
        el.hidden = !isVariantAllowed(el.getAttribute("data-variant"), active);
      });

      if (!initialSurfaceResolved) {
        initialSurfaceResolved = true;
        const path = window.location.pathname;
        if (path === "/" || path === "/app" || path === "/dashboard") {
          setSurface(defaultSurfaceForMode(modeInfo.mode), false);
        }
      }

      const basePromises = [
        fetchJson("/api/portal/overview").catch(() => null),
        fetchJson("/api/commercial/tiers").catch(() => null),
        fetchJson("/api/plan/dag").catch(() => null),
        fetchJson("/api/plan/audit-headers").catch(() => null),
        fetchJson("/api/rulesync/status").catch(() => null),
        fetchJson("/api/tokens/summary").catch(() => null),
        fetchJson("/api/drift/parity").catch(() => null),
        fetchJson("/api/merkle/epochs").catch(() => null),
        fetchJson("/api/observability/workflows").catch(() => null),
      ];

      const [overview, tiers, dag, audit, rulesync, tokens, parity, merkle, workflows] =
        await Promise.all(basePromises);

      const [wsStatus, fleetNodes, caps, comps, report, complianceDocs] = await Promise.all([
        active.local ? fetchJson("/api/workspace/status").catch(() => null) : null,
        active.control_center ? fetchJson("/api/fleet/nodes").catch(() => null) : null,
        active.saas ? fetchJson("/api/capabilities").catch(() => null) : null,
        active.saas ? fetchJson("/api/comparatives").catch(() => null) : null,
        active.saas ? fetchJson("/api/reports/multi-agentic-comparison").catch(() => null) : null,
        active.saas || active.control_center
          ? fetchJson("/api/compliance/documentation").catch(() => null)
          : null,
      ]);

      scheduleRender(() => {
        if (overview) renderOverview(overview);
        if (tiers) renderTiers(tiers);
        if (dag && audit) renderDag(dag, audit);
        if (rulesync) {
          const badge = document.getElementById("rulesync-status-badge");
          if (rulesync.container_mode) {
            badge.textContent = "CONTAINER MODE (Enforced on Nodes)";
            badge.className = "badge badge-accent";
          } else {
            badge.textContent = rulesync.clean
              ? `CLEAN (${rulesync.artifacts_verified} artifacts)`
              : "DRIFT DETECTED";
            badge.className = "badge " + (rulesync.clean ? "badge-gain" : "badge-warn");
          }
          document.getElementById("rulesync-detail").textContent = JSON.stringify(rulesync, null, 2);
        }
        renderOperations(tokens || {}, parity || {}, merkle || {}, workflows || {});

        if (wsStatus) {
          document.getElementById("workspace-status-json").textContent = JSON.stringify(wsStatus, null, 2);
        }
        if (fleetNodes) {
          if (modeInfo.mode === "control-center") {
            const sum = fleetNodes.summary || {};
            document.getElementById("kpi-plans").textContent = `${sum.total_nodes || 0} nodes`;
            document.getElementById("kpi-plans-badge").textContent = `${sum.healthy_nodes || 0} Healthy`;
            document.getElementById("kpi-tokens").textContent = Number(sum.total_tokens_saved || 0).toLocaleString();
            document.getElementById("kpi-tokens-badge").textContent = `Net $${Number(sum.total_net_savings_usd || 0).toFixed(4)}`;
            document.getElementById("kpi-merkle").textContent = `${sum.total_active_worktrees || 0} worktrees`;
            document.getElementById("kpi-merkle-badge").textContent = "Fleet Active";
          }
          renderFleetNodes(fleetNodes);
        }
        if (caps && comps) initCapabilities(caps, comps);
        if (report) {
          document.getElementById("report-source-path").textContent = report.source_path;
          document.getElementById("report-content").innerHTML = renderMarkdown(report.markdown);
        }
        if (complianceDocs) {
          const u = complianceDocs.undertakings || {};
          const uGrid = document.getElementById("compliance-undertakings-grid");
          if (uGrid) {
            uGrid.innerHTML = [
              ["Zero-Source-Egress Guarantee", u.zero_source_egress],
              ["Latest-Snapshot Telemetry", u.snapshot_telemetry],
              ["Asymmetric Ed25519 Licensing", u.asymmetric_licensing],
              ["UCC § 2-316 Warranty Disclaimer", u.warranty_disclaimer],
            ]
              .map(
                ([title, body]) => `<div class="card" style="padding:12px;">
                  <strong>${escapeHtml(title)}</strong>
                  <p style="margin:6px 0 0; color:var(--text-secondary); font-size:13px;">${escapeHtml(body || "")}</p>
                </div>`
              )
              .join("");
          }
          const rows = complianceDocs.capabilities || [];
          const tbody = document.getElementById("compliance-docs-tbody");
          if (tbody) {
            tbody.innerHTML = rows.length
              ? rows
                  .map(
                    (c) => `<tr>
                      <td><strong>${escapeHtml(c.name)}</strong></td>
                      <td>${escapeHtml(c.audience)}</td>
                      <td>${escapeHtml(c.instructions)}</td>
                      <td>${escapeHtml(c.privacy_statement)}</td>
                      <td>${escapeHtml(c.disclaimer)}</td>
                    </tr>`
                  )
                  .join("")
              : '<tr><td colspan="5">No compliance documentation entries found.</td></tr>';
          }
        }
      });
    } catch (err) {
      document.getElementById("inspector-json").textContent = `Refresh error: ${err.message}`;
    }
  }

  // Event wiring
  THEME_SELECT.addEventListener("change", (e) => setTheme(e.target.value));
  document.getElementById("btn-toggle-sidebar").addEventListener("click", cycleSidebar);
  document.getElementById("btn-toggle-inspector").addEventListener("click", () => toggleInspector());
  document.getElementById("btn-close-inspector").addEventListener("click", () => toggleInspector(false));
  document.getElementById("nav-inspector").addEventListener("click", () => toggleInspector(true));
  document.getElementById("btn-toggle-zen").addEventListener("click", () => toggleZen());
  ZEN_EXIT_FAB.addEventListener("click", () => toggleZen(false));
  document.getElementById("btn-refresh-all").addEventListener("click", refreshAll);

  const openCmd = () => CMD_DIALOG.showModal();
  document.getElementById("btn-cmd-palette").addEventListener("click", openCmd);
  document.getElementById("nav-cmd-palette").addEventListener("click", openCmd);
  document.getElementById("btn-close-cmd").addEventListener("click", () => CMD_DIALOG.close());
  document.getElementById("cmd-refresh").addEventListener("click", () => {
    CMD_DIALOG.close();
    refreshAll();
  });

  document.querySelectorAll("[data-nav-surface], [data-jump-surface]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.getAttribute("data-nav-surface") || btn.getAttribute("data-jump-surface");
      setSurface(target);
    });
  });

  document.querySelectorAll("[data-cmd-surface]").forEach((btn) => {
    btn.addEventListener("click", () => {
      setSurface(btn.getAttribute("data-cmd-surface"));
      CMD_DIALOG.close();
    });
  });

  document.querySelectorAll("[data-cmd-theme]").forEach((btn) => {
    btn.addEventListener("click", () => {
      setTheme(btn.getAttribute("data-cmd-theme"));
      CMD_DIALOG.close();
    });
  });

  document.getElementById("btn-pii-mask").addEventListener("click", async () => {
    const text = document.getElementById("pii-input").value;
    const out = document.getElementById("pii-output");
    try {
      const res = await fetchJson("/api/security/pii-mask", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ text }),
      });
      out.textContent = JSON.stringify(res, null, 2);
    } catch (err) {
      out.textContent = `Error: ${err.message}`;
    }
  });

  // Global keyboard shortcuts (Cmd/Ctrl + K, B, I, Shift+F)
  document.addEventListener("keydown", (e) => {
    const mod = e.metaKey || e.ctrlKey;
    if (mod && e.key.toLowerCase() === "k") {
      e.preventDefault();
      CMD_DIALOG.open ? CMD_DIALOG.close() : CMD_DIALOG.showModal();
    } else if (mod && e.key.toLowerCase() === "b") {
      e.preventDefault();
      cycleSidebar();
    } else if (mod && e.key.toLowerCase() === "i") {
      e.preventDefault();
      toggleInspector();
    } else if (mod && e.shiftKey && e.key.toLowerCase() === "f") {
      e.preventDefault();
      toggleZen();
    } else if (e.key === "Escape" && !DRAWER.hidden) {
      toggleInspector(false);
    }
  });

  if (channel) {
    channel.onmessage = (ev) => {
      if (ev.data?.type === "theme") setTheme(ev.data.theme, false);
      if (ev.data?.type === "surface") setSurface(ev.data.surface, false);
    };
  }

  // Boot
  try {
    const savedTheme = localStorage.getItem("percipience.theme");
    if (savedTheme) setTheme(savedTheme, false);
    const savedSidebar = localStorage.getItem("percipience.sidebar");
    if (savedSidebar) SHELL.setAttribute("data-sidebar", savedSidebar);
  } catch (_) {}

  document.getElementById("cap-search").addEventListener("input", renderCapabilitiesGrid);
  document.getElementById("cap-category").addEventListener("change", renderCapabilitiesGrid);

  document.getElementById("btn-emit-heartbeat").addEventListener("click", async () => {
    const res = await fetchJson("/api/workspace/heartbeat/emit", { method: "POST" });
    document.getElementById("workspace-status-json").textContent = JSON.stringify(res, null, 2);
  });
  document.getElementById("btn-remote-gate").addEventListener("click", async () => {
    const res = await fetchJson("/api/workspace/remote/gate", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({}),
    });
    document.getElementById("workspace-status-json").textContent = JSON.stringify(res, null, 2);
  });
  document.getElementById("btn-remote-rulesync").addEventListener("click", async () => {
    const res = await fetchJson("/api/workspace/remote/rulesync", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({}),
    });
    document.getElementById("workspace-status-json").textContent = JSON.stringify(res, null, 2);
  });
  document.getElementById("btn-fleet-dispatch").addEventListener("click", async () => {
    const tenant_id = document.getElementById("cc-tenant-filter").value || "";
    const target_node_id = document.getElementById("dispatch-node-id").value || "node-alpha";
    const action = document.getElementById("dispatch-action").value;
    const res = await fetchJson("/api/fleet/dispatch", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ tenant_id, target_node_id, action, args: {} }),
    });
    document.getElementById("fleet-dispatch-result").textContent = JSON.stringify(res, null, 2);
  });
  document.getElementById("btn-cc-save-token").addEventListener("click", () => {
    const tok = document.getElementById("cc-auth-token").value.trim();
    try {
      if (tok) sessionStorage.setItem("percipience.bearer", tok);
      else sessionStorage.removeItem("percipience.bearer");
    } catch (_) {}
    refreshAll();
  });
  document.getElementById("btn-cc-filter").addEventListener("click", async () => {
    const tid = document.getElementById("cc-tenant-filter").value.trim();
    const url = tid ? `/api/fleet/nodes?tenant_id=${encodeURIComponent(tid)}` : "/api/fleet/nodes";
    const fleetNodes = await fetchJson(url);
    renderFleetNodes(fleetNodes, "No fleet heartbeats for tenant.");
  });
  document.getElementById("btn-upload-ws-license").addEventListener("click", async () => {
    const raw = document.getElementById("ws-license-json").value.trim();
    const out = document.getElementById("workspace-status-json");
    try {
      const res = await fetchJson("/api/workspace/license/upload", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: raw,
      });
      out.textContent = JSON.stringify(res, null, 2);
    } catch (err) {
      out.textContent = `License upload failed: ${err.message}`;
    }
  });
  document.getElementById("btn-import-cc-license").addEventListener("click", async () => {
    const raw = document.getElementById("cc-license-json").value.trim();
    const out = document.getElementById("fleet-dispatch-result");
    try {
      const res = await fetchJson("/api/control-center/license/import", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: raw,
      });
      out.textContent = JSON.stringify(res, null, 2);
    } catch (err) {
      out.textContent = `License import failed: ${err.message}`;
    }
  });
  document.getElementById("btn-create-account").addEventListener("click", async () => {
    const org_name = document.getElementById("saas-org-name").value || "Acme Corp";
    const admin_email = document.getElementById("saas-admin-email").value || "ops@acme.io";
    const control_center_url = document.getElementById("saas-cc-url").value || "http://127.0.0.1:3100";
    const tier = document.getElementById("saas-tier").value;
    const acceptEl = document.getElementById("saas-accept-compliance");
    const accepted_compliance_version = acceptEl && acceptEl.checked ? "1.0.0" : null;
    const res = await fetchJson("/api/saas/accounts", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ org_name, admin_email, tier, control_center_url, accepted_compliance_version }),
    });
    document.getElementById("saas-account-result").textContent = JSON.stringify(res, null, 2);
  });
  document.getElementById("btn-mint-license").addEventListener("click", async () => {
    const tenant_id = document.getElementById("lic-tenant-id").value || "tenant_acme_corp";
    const control_center_url = document.getElementById("lic-cc-url").value || "http://127.0.0.1:3100";
    const tier = document.getElementById("lic-tier").value;
    const res = await fetchJson("/api/saas/licenses/mint", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ tenant_id, tier, control_center_url }),
    });
    document.getElementById("saas-license-result").textContent = JSON.stringify(res.license || res, null, 2);
  });

  initTabs();
  const path = window.location.pathname;
  const initialSurface =
    path === "/workspace"
      ? "workspace"
      : path === "/control-center"
      ? "control-center"
      : path === "/onboarding"
      ? "onboarding"
      : path === "/capabilities"
      ? "capabilities"
      : path === "/reports/multi-agentic-comparison"
      ? "comparison"
      : path === "/compliance-docs"
      ? "compliance-docs"
      : "showcase";
  setSurface(initialSurface, false);
  refreshAll();
})();
