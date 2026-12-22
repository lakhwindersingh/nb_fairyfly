(() => {
  const SHELL = document.getElementById("app-shell");
  const THEME_SELECT = document.getElementById("theme-select");
  const BREADCRUMB = document.getElementById("surface-breadcrumb");
  const DRAWER = document.getElementById("inspector-drawer");
  const CMD_DIALOG = document.getElementById("cmd-dialog");
  const ZEN_EXIT_FAB = document.getElementById("zen-exit-fab");

  const SURFACE_TITLES = {
    showcase: "Overview",
    compare: "Industry Comparison & Benchmarks",
    "get-started": "Install, Adopt & Orchestrate Plans",
    workspace: "Local Workspace Portal (a)",
    "control-center": "Enterprise Control Center (b)",
    onboarding: "Pricing & Onboarding (c)",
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
    const reportEl = document.getElementById("report-content");
    if (reportEl && reportEl.querySelector(".mermaid")) {
      void renderMermaidDiagrams(reportEl);
    }
  }

  let lastActiveSurfaces = { local: false, control_center: false, saas: false };

  function syncKpiStripVisibility(surface) {
    const kpi = document.getElementById("kpi-pulse-strip");
    if (!kpi) return;
    const variantOk = Boolean(lastActiveSurfaces.local || lastActiveSurfaces.control_center);
    const surfaceOk = ["workspace", "control-center", "governance", "operations"].includes(surface);
    kpi.hidden = !(variantOk && surfaceOk);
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
    syncKpiStripVisibility(surface);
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
        tab.addEventListener("click", () => {
          if (!tab.disabled) activate(tab);
        });
        tab.addEventListener("keydown", (e) => {
          let nextIdx = null;
          if (e.key === "ArrowRight") nextIdx = (idx + 1) % tabs.length;
          else if (e.key === "ArrowLeft") nextIdx = (idx - 1 + tabs.length) % tabs.length;
          else if (e.key === "Home") nextIdx = 0;
          else if (e.key === "End") nextIdx = tabs.length - 1;
          if (nextIdx !== null && !tabs[nextIdx].disabled) {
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

  let cachedTiersData = null;

  function renderTiers(data) {
    cachedTiersData = data;
    const cycleEl = document.getElementById("showcase-billing-cycle");
    const cycle = cycleEl ? cycleEl.value : "monthly";
    const tbody = document.getElementById("tiers-tbody");
    tbody.innerHTML = (data.tiers || [])
      .map((t) => {
        const isRfq = t.pricing_visibility === "rfq";
        const priceHtml = isRfq
          ? `<span class="badge badge-accent">Request for Quote</span>`
          : cycle === "yearly"
            ? `$${Number(t.yearly_price_usd ?? t.price_usd * 12).toLocaleString()}/yr`
            : `$${Number(t.monthly_price_usd ?? t.price_usd).toLocaleString()}/mo`;
        return `
      <tr>
        <td><strong>${t.name}</strong></td>
        <td class="tabular-nums">${t.tier}</td>
        <td class="tabular-nums">${t.seats}</td>
        <td class="tabular-nums">${priceHtml}</td>
        <td><span class="badge ${t.allows_custom_agents ? "badge-gain" : "badge-warn"}">${t.allows_custom_agents ? "YES" : "NO"}</span></td>
        <td><span class="badge ${t.allows_sealed_nbpack ? "badge-gain" : "badge-warn"}">${t.allows_sealed_nbpack ? "YES" : "NO"}</span></td>
        <td><span class="badge ${t.allows_multi_cloud ? "badge-gain" : "badge-warn"}">${t.allows_multi_cloud ? "YES" : "NO"}</span></td>
      </tr>`;
      })
      .join("");

    const indTbody = document.getElementById("individual-tiers-tbody");
    if (indTbody) {
      indTbody.innerHTML = (data.individual_tiers || [])
        .map((it) => {
          const p =
            cycle === "yearly"
              ? `$${Number(it.yearly_price_usd || 0).toLocaleString()}/yr ($${Number(it.yearly_effective_monthly_usd || 0)}/mo)`
              : `$${Number(it.monthly_price_usd || 0).toLocaleString()}/mo`;
          const opts = (it.payment_options || []).join(" · ");
          return `
        <tr>
          <td><strong>${escapeHtml(it.name)}</strong></td>
          <td class="tabular-nums">${escapeHtml(it.tier)}</td>
          <td class="tabular-nums">${p}</td>
          <td>${escapeHtml(opts)}</td>
          <td>${escapeHtml(it.highlights || "")}</td>
        </tr>`;
        })
        .join("");
    }
  }

  function renderSubscriptions(subData) {
    const tbody = document.getElementById("saas-subscriptions-tbody");
    if (!tbody) return;
    const subs = (subData && subData.subscriptions) || [];
    tbody.innerHTML = subs.length
      ? subs
          .map(
            (s) => `<tr>
              <td class="tabular-nums">${escapeHtml(s.subscription_id)}</td>
              <td class="tabular-nums"><strong>${escapeHtml(s.tenant_id)}</strong></td>
              <td class="tabular-nums">${escapeHtml(s.tier)}</td>
              <td><span class="badge badge-accent">${escapeHtml(s.billing_cycle)}</span></td>
              <td class="tabular-nums">$${Number(s.billed_amount_usd || 0).toLocaleString()}</td>
              <td class="tabular-nums">${escapeHtml(String(s.current_period_end || "").slice(0, 10))}</td>
              <td><span class="badge ${s.status === "ACTIVE" ? "badge-gain" : "badge-warn"}">${escapeHtml(s.status)}</span></td>
            </tr>`
          )
          .join("")
      : '<tr><td colspan="7">No subscriptions recorded in this session.</td></tr>';
  }

  function renderDag(dag, audit) {
    const badge = document.getElementById("dag-header-status");
    const syncedFrom = Array.isArray(dag.consolidated_from_nodes) ? dag.consolidated_from_nodes.length : 0;
    const syncSuffix = syncedFrom > 0 ? ` · Pulled from ${syncedFrom} node(s)` : "";
    badge.textContent = audit.uniform
      ? `Uniform (${audit.total_plans}/${audit.total_plans})${syncSuffix}`
      : `Non-Uniform (${audit.non_uniform_plans} issues)${syncSuffix}`;
    badge.className = "badge " + (audit.uniform ? "badge-gain" : "badge-loss");

    const nodes = Object.values(dag.nodes || {}).sort((a, b) => a.layer - b.layer);
    document.getElementById("dag-tbody").innerHTML = nodes.length
      ? nodes
          .map(
            (n) => `
      <tr>
        <td class="tabular-nums"><strong>${escapeHtml(n.plan_id)}</strong>${n.source_node ? `<div style="font-size:11px;color:var(--text-muted);">${escapeHtml(n.source_node)}</div>` : ""}</td>
        <td class="tabular-nums">L${n.layer}</td>
        <td><span class="badge ${n.implemented || n.status === "implemented" ? "badge-gain" : "badge-warn"}">${escapeHtml(n.maturity_stage || n.status || (n.implemented ? "COMPLETED" : "PENDING"))}</span></td>
        <td class="tabular-nums">${(n.predecessors || []).map((p) => (typeof p === "string" ? p : p.plan_id)).join(", ") || "—"}</td>
        <td class="tabular-nums">${(n.successors || []).join(", ") || "—"}</td>
      </tr>`
          )
          .join("")
      : '<tr><td colspan="5">Waiting for fleet node heartbeats with mounted .nb/plan...</td></tr>';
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

  const TIER_META = {
    free: { label: "FREE TIER", cls: "badge-gain" },
    team: { label: "TEAM+ TIER", cls: "badge-accent" },
    business: { label: "BUSINESS+ TIER", cls: "badge-warn" },
    enterprise: { label: "ENTERPRISE TIER", cls: "badge-loss" },
  };

  function renderCapabilitiesGrid() {
    const q = (document.getElementById("cap-search").value || "").toLowerCase().trim();
    const cat = document.getElementById("cap-category").value || "all";
    const tierFilter = (document.getElementById("cap-tier")?.value || "all").toLowerCase();
    const filtered = cachedCapabilities.filter((c) => {
      const capTier = (c.min_tier || "free").toLowerCase();
      if (tierFilter !== "all" && capTier !== tierFilter) return false;
      if (cat !== "all" && c.category_slug !== cat) return false;
      if (!q) return true;
      return (
        (c.code || "").toLowerCase().includes(q) ||
        (c.title || "").toLowerCase().includes(q) ||
        (c.description || "").toLowerCase().includes(q) ||
        (c.cli || "").toLowerCase().includes(q) ||
        capTier.includes(q)
      );
    });
    document.getElementById("capabilities-grid").innerHTML = filtered
      .map((c) => {
        const capTier = (c.min_tier || "free").toLowerCase();
        const tMeta = TIER_META[capTier] || TIER_META.free;
        return `
      <article class="card">
        <div style="display:flex; justify-content:space-between; align-items:center; flex-wrap:wrap; gap:6px;">
          <span class="badge badge-accent">${escapeHtml(c.code)}</span>
          <span class="badge ${tMeta.cls}">${tMeta.label}</span>
          <span class="badge badge-gain">${escapeHtml(c.category)}</span>
        </div>
        <h3 style="margin:0; font-size:15px;">${escapeHtml(c.title)}</h3>
        <p style="margin:0; color:var(--text-secondary); font-size:13px;">${escapeHtml(c.description)}</p>
        <div style="font-size:12px; color:var(--text-muted);" class="tabular-nums">
          <strong>${escapeHtml(c.sla_label || "")}</strong> ${escapeHtml(c.sla_val || "")} · ${escapeHtml(c.stat_val || "")}
        </div>
        <pre class="mono-box" style="margin:0;">${escapeHtml(c.cli || "")}</pre>
      </article>`;
      })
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
        const lang = line.trim().slice(3).trim().toLowerCase();
        const code = [];
        i++;
        while (i < lines.length && !lines[i].trim().startsWith("```")) {
          code.push(lines[i]);
          i++;
        }
        const rawCode = code.join("\n");
        const looksLikeMermaid =
          lang === "mermaid" ||
          /^(flowchart|graph|sequenceDiagram|stateDiagram|classDiagram|erDiagram)\b/.test(rawCode.trim());
        if (looksLikeMermaid) {
          out.push(
            `<div class="mermaid-wrap" style="margin:14px 0; padding:14px; border:1px solid var(--border-subtle, #cbd5e1); border-radius:10px; background:var(--surface-subtle, #f8fafc); overflow-x:auto;"><div class="mermaid" data-mermaid-src="${escapeHtml(rawCode)}">${escapeHtml(rawCode)}</div></div>`
          );
        } else {
          out.push(`<pre><code>${escapeHtml(rawCode)}</code></pre>`);
        }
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

  function renderFallbackFlowchartSvg(src) {
    const lines = String(src || "").split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
    const isLR = /^flowchart\s+LR|^graph\s+LR/i.test(lines[0] || "");
    const nodes = new Map();
    const edges = [];

    const parseNodeToken = (tok) => {
      const m = tok.trim().match(/^([A-Za-z0-9_-]+)\s*(?:\[(.*?)\]|\{(.*?)\}|\((.*?)\))?$/);
      if (!m) return null;
      const id = m[1];
      const label = m[2] || m[3] || m[4] || (nodes.has(id) ? nodes.get(id).label : id);
      const shape = m[3] ? "diamond" : "rect";
      if (!nodes.has(id)) nodes.set(id, { id, label, shape });
      else if (m[2] || m[3] || m[4]) nodes.set(id, { id, label, shape });
      return id;
    };

    for (let i = 1; i < lines.length; i++) {
      const l = lines[i];
      if (/^(subgraph|end|direction|classDef|style)\b/i.test(l)) continue;
      const edgeMatch = l.match(/^(.+?)\s*(?:--\s*([^->]+?)\s*-->|-->\|([^|]+)\||-->)\s*(.+)$/);
      if (edgeMatch) {
        const fromId = parseNodeToken(edgeMatch[1]);
        const label = (edgeMatch[2] || edgeMatch[3] || "").trim();
        const toId = parseNodeToken(edgeMatch[4]);
        if (fromId && toId) edges.push({ from: fromId, to: toId, label });
      }
    }

    if (nodes.size === 0) return null;
    const order = Array.from(nodes.keys());
    const boxW = 240;
    const boxH = 44;
    const gap = isLR ? 64 : 38;
    const pad = 24;
    const coords = new Map();
    order.forEach((id, idx) => {
      const x = isLR ? pad + idx * (boxW + gap) : pad;
      const y = isLR ? pad + 20 : pad + idx * (boxH + gap);
      coords.set(id, { x, y, cx: x + boxW / 2, cy: y + boxH / 2 });
    });

    const totalW = isLR ? pad * 2 + order.length * (boxW + gap) - gap : pad * 2 + boxW + 140;
    const totalH = isLR ? pad * 2 + boxH + 80 : pad * 2 + order.length * (boxH + gap) - gap;

    const svgEdges = edges
      .map((e, idx) => {
        const a = coords.get(e.from);
        const b = coords.get(e.to);
        if (!a || !b) return "";
        const backEdge = order.indexOf(e.to) <= order.indexOf(e.from);
        if (backEdge && !isLR) {
          const rx = a.x + boxW + 38 + (idx % 3) * 16;
          const d = `M ${a.x + boxW} ${a.cy} L ${rx} ${a.cy} L ${rx} ${b.cy} L ${b.x + boxW} ${b.cy}`;
          return `<path d="${d}" fill="none" stroke="var(--accent)" stroke-width="1.8" marker-end="url(#m-arrow)" />` +
            (e.label ? `<text x="${rx + 6}" y="${(a.cy + b.cy) / 2}" fill="var(--text-secondary)" font-size="11">${escapeHtml(e.label)}</text>` : "");
        }
        const x1 = isLR ? a.x + boxW : a.cx;
        const y1 = isLR ? a.cy : a.y + boxH;
        const x2 = isLR ? b.x : b.cx;
        const y2 = isLR ? b.cy : b.y;
        const lx = (x1 + x2) / 2 + (isLR ? 0 : 8);
        const ly = (y1 + y2) / 2 + (isLR ? -8 : 4);
        return `<line x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}" stroke="var(--text-secondary)" stroke-width="1.8" marker-end="url(#m-arrow)" />` +
          (e.label ? `<text x="${lx}" y="${ly}" fill="var(--accent)" font-size="11" font-weight="600">${escapeHtml(e.label)}</text>` : "");
      })
      .join("");

    const svgNodes = order
      .map((id) => {
        const n = nodes.get(id);
        const c = coords.get(id);
        const stroke = n.shape === "diamond" ? "var(--accent)" : "var(--border)";
        const rx = n.shape === "diamond" ? 18 : 8;
        const shortLabel = n.label.length > 34 ? n.label.slice(0, 32) + "…" : n.label;
        return `<g>
          <rect x="${c.x}" y="${c.y}" width="${boxW}" height="${boxH}" rx="${rx}" fill="var(--surface-1)" stroke="${stroke}" stroke-width="1.6" />
          <text x="${c.cx}" y="${c.cy + 4}" text-anchor="middle" fill="var(--text-primary)" font-size="12" font-weight="600">${escapeHtml(shortLabel)}</text>
        </g>`;
      })
      .join("");

    return `<svg viewBox="0 0 ${totalW} ${totalH}" width="100%" style="max-width:${totalW}px; height:auto; display:block;">
      <defs>
        <marker id="m-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
          <path d="M 0 1 L 10 5 L 0 9 z" fill="var(--accent)" />
        </marker>
      </defs>
      ${svgEdges}
      ${svgNodes}
    </svg>`;
  }

  let mermaidRenderSeq = 0;

  async function renderMermaidDiagrams(rootEl) {
    if (!rootEl) return;
    const els = Array.from(rootEl.querySelectorAll(".mermaid"));
    if (!els.length) return;
    const themeAttr = document.documentElement.getAttribute("data-theme") || "enterprise-dark";
    const isLight = themeAttr === "corporate-light";

    els.forEach((el) => {
      const wrap = el.closest(".mermaid-wrap");
      if (wrap) {
        wrap.style.background = isLight ? "#f8fafc" : "#0b1220";
        wrap.style.borderColor = isLight ? "#cbd5e1" : "#1e293b";
      }
    });

    if (window.mermaid && typeof window.mermaid.initialize === "function") {
      try {
        window.mermaid.initialize({
          startOnLoad: false,
          theme: isLight ? "default" : "dark",
          themeVariables: isLight
            ? {
                darkMode: false,
                background: "#f8fafc",
                primaryColor: "#e0f2fe",
                primaryTextColor: "#0f172a",
                primaryBorderColor: "#0284c7",
                lineColor: "#334155",
                secondaryColor: "#f1f5f9",
                tertiaryColor: "#ffffff",
                edgeLabelBackground: "#ffffff",
                clusterBkg: "#f1f5f9",
                clusterBorder: "#94a3b8",
                textColor: "#0f172a",
              }
            : {
                darkMode: true,
                background: "#0b1220",
                primaryColor: "#1e293b",
                primaryTextColor: "#f8fafc",
                primaryBorderColor: "#38bdf8",
                lineColor: "#94a3b8",
                secondaryColor: "#0f172a",
                tertiaryColor: "#1e293b",
                edgeLabelBackground: "#0f172a",
                clusterBkg: "#0f172a",
                clusterBorder: "#334155",
                textColor: "#f8fafc",
              },
          securityLevel: "loose",
        });
        if (typeof window.mermaid.render === "function") {
          for (const el of els) {
            const src = el.getAttribute("data-mermaid-src") || el.textContent || "";
            const renderId = `mmd_${++mermaidRenderSeq}_${Date.now()}`;
            const { svg } = await window.mermaid.render(renderId, src);
            el.innerHTML = svg;
          }
          return;
        }
        els.forEach((el) => {
          const src = el.getAttribute("data-mermaid-src");
          if (src) {
            el.removeAttribute("data-processed");
            el.textContent = src;
          }
        });
        await window.mermaid.run({ nodes: els });
        return;
      } catch (_) {}
    }
    els.forEach((el) => {
      const src = el.getAttribute("data-mermaid-src") || el.textContent || "";
      const svg = renderFallbackFlowchartSvg(src);
      if (svg) el.innerHTML = svg;
    });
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
      lastActiveSurfaces = active;
      SHELL.setAttribute("data-mode", modeInfo.mode);
      document.querySelectorAll("[data-variant]").forEach((el) => {
        el.hidden = !isVariantAllowed(el.getAttribute("data-variant"), active);
      });
      syncKpiStripVisibility(SHELL.getAttribute("data-surface") || "");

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

      const [wsStatus, fleetNodes, caps, comps, report, complianceDocs, saasSubs] = await Promise.all([
        active.local ? fetchJson("/api/workspace/status").catch(() => null) : null,
        active.control_center ? fetchJson("/api/fleet/nodes").catch(() => null) : null,
        active.saas || active.control_center ? fetchJson("/api/capabilities").catch(() => null) : null,
        active.saas ? fetchJson("/api/comparatives").catch(() => null) : null,
        active.saas ? fetchJson("/api/reports/multi-agentic-comparison").catch(() => null) : null,
        active.saas || active.control_center
          ? fetchJson("/api/compliance/documentation").catch(() => null)
          : null,
        active.saas ? fetchJson("/api/saas/subscriptions").catch(() => null) : null,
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
        if (caps) initCapabilities(caps, comps || { categories: [] });
        if (report) {
          document.getElementById("report-source-path").textContent = report.source_path;
          const reportEl = document.getElementById("report-content");
          reportEl.innerHTML = renderMarkdown(report.markdown);
          void renderMermaidDiagrams(reportEl);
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
        if (saasSubs) renderSubscriptions(saasSubs);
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
  document.getElementById("cap-tier")?.addEventListener("change", renderCapabilitiesGrid);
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
  const cycleSelect = document.getElementById("showcase-billing-cycle");
  if (cycleSelect) {
    cycleSelect.addEventListener("change", () => {
      if (cachedTiersData) renderTiers(cachedTiersData);
    });
  }
  function activateOnboardingTab(tabId) {
    const tab = document.getElementById(tabId);
    if (tab && !tab.disabled) tab.click();
  }

  function syncSaasAuthGate(label, autoTabId) {
    let tok = "";
    try {
      tok = sessionStorage.getItem("percipience.bearer") || "";
    } catch (_) {}
    const authed = Boolean(tok);
    const tier = ((document.getElementById("saas-tier") || {}).value || "enterprise");
    const pid = ((document.getElementById("saas-payment-id") || {}).value || "").trim();
    const canCreate = authed && (tier === "free" || Boolean(pid));

    const tabPay = document.getElementById("tab-onb-pay");
    const tabAcc = document.getElementById("tab-onb-account");
    const tabLic = document.getElementById("tab-onb-license");
    if (tabPay) tabPay.disabled = !authed;
    if (tabAcc) tabAcc.disabled = !canCreate;
    if (tabLic) tabLic.disabled = !authed;

    const badge = document.getElementById("saas-auth-badge");
    const signout = document.getElementById("btn-saas-signout");
    if (signout) signout.hidden = !authed;
    if (badge) {
      badge.textContent = authed ? (label ? `Authenticated (${label})` : "Authenticated") : "Sign-in Required";
      badge.className = authed ? "badge badge-gain" : "badge badge-warn";
    }
    if (!authed) {
      activateOnboardingTab("tab-onb-auth");
    } else if (autoTabId) {
      activateOnboardingTab(autoTabId);
    }
  }
  syncSaasAuthGate();

  const btnSaasRegister = document.getElementById("btn-saas-register");
  if (btnSaasRegister) {
    btnSaasRegister.addEventListener("click", async () => {
      const full_name = (document.getElementById("saas-reg-name") || {}).value || "";
      const email = (document.getElementById("saas-reg-email") || {}).value || "";
      const password = (document.getElementById("saas-reg-password") || {}).value || "";
      const out = document.getElementById("saas-auth-result");
      try {
        const res = await fetchJson("/api/saas/auth/register", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ full_name, email, password, tenant_scope: "*" }),
        });
        if (res && res.access_token) {
          sessionStorage.setItem("percipience.bearer", res.access_token);
          if (out) out.textContent = `Registered and signed in as ${res.user.email}. Tabs (2) and (4) are now enabled.`;
          syncSaasAuthGate(res.user.email, "tab-onb-pay");
          refreshAll();
        }
      } catch (err) {
        if (out) out.textContent = `Registration failed: ${err.message}`;
      }
    });
  }

  const btnSaasSignin = document.getElementById("btn-saas-signin");
  if (btnSaasSignin) {
    btnSaasSignin.addEventListener("click", async () => {
      const email = (document.getElementById("saas-login-email") || {}).value || "";
      const password = (document.getElementById("saas-login-password") || {}).value || "";
      const out = document.getElementById("saas-auth-result");
      try {
        const res = await fetchJson("/api/saas/auth/login", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ email, password }),
        });
        if (res && res.access_token) {
          sessionStorage.setItem("percipience.bearer", res.access_token);
          if (out) out.textContent = `Signed in as ${res.user.email}. Tabs (2) and (4) are now enabled.`;
          syncSaasAuthGate(res.user.email, "tab-onb-pay");
          refreshAll();
        }
      } catch (err) {
        if (out) out.textContent = `Sign-in failed: ${err.message}`;
      }
    });
  }

  const btnSaasSignout = document.getElementById("btn-saas-signout");
  if (btnSaasSignout) {
    btnSaasSignout.addEventListener("click", () => {
      try {
        sessionStorage.removeItem("percipience.bearer");
      } catch (_) {}
      const pidInput = document.getElementById("saas-payment-id");
      if (pidInput) pidInput.value = "";
      syncSaasAuthGate();
      const out = document.getElementById("saas-auth-result");
      if (out) out.textContent = "Signed out. Authenticate above to enable Tabs (2), (3), and (4).";
    });
  }

  const payTierEl = document.getElementById("pay-tier");
  const saasTierEl = document.getElementById("saas-tier");
  const payCycleEl = document.getElementById("pay-cycle");
  const saasCycleEl = document.getElementById("saas-billing-cycle");
  const syncCreateButtonState = () => {
    const btnCreate = document.getElementById("btn-create-account");
    const tier = (saasTierEl || {}).value || "enterprise";
    const pid = ((document.getElementById("saas-payment-id") || {}).value || "").trim();
    if (btnCreate) {
      btnCreate.disabled = tier !== "free" && !pid;
    }
    syncSaasAuthGate();
  };
  if (payTierEl && saasTierEl) {
    payTierEl.addEventListener("change", () => {
      saasTierEl.value = payTierEl.value;
      syncCreateButtonState();
    });
    saasTierEl.addEventListener("change", () => {
      payTierEl.value = saasTierEl.value;
      syncCreateButtonState();
    });
  }
  if (payCycleEl && saasCycleEl) {
    payCycleEl.addEventListener("change", () => {
      saasCycleEl.value = payCycleEl.value;
    });
    saasCycleEl.addEventListener("change", () => {
      payCycleEl.value = saasCycleEl.value;
    });
  }

  const btnSaasPay = document.getElementById("btn-saas-pay");
  if (btnSaasPay) {
    btnSaasPay.addEventListener("click", async () => {
      const payer_email = (document.getElementById("saas-admin-email") || {}).value ||
        (document.getElementById("saas-login-email") || {}).value ||
        (document.getElementById("saas-reg-email") || {}).value || "ops@acme.io";
      const tier = (payTierEl || saasTierEl || {}).value || "enterprise";
      const billing_cycle = (payCycleEl || saasCycleEl || {}).value || "monthly";
      const account_type = (document.getElementById("pay-account-type") || {}).value || "individual";
      const card_last4 = (document.getElementById("pay-card-last4") || {}).value || "4242";
      const payment_method_token = (document.getElementById("pay-method-token") || {}).value || "pm_card_visa";
      try {
        const co = await fetchJson("/api/saas/payments/checkout", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ payer_email, tier, billing_cycle, account_type }),
        });
        if (co.payment && co.payment.checkout_url) {
          window.open(co.payment.checkout_url, "_blank", "noopener");
        }
        const pid = co.payment && co.payment.payment_id;
        let finalPay = co.payment;
        if (pid && co.payment.status !== "PAID") {
          const cf = await fetchJson("/api/saas/payments/confirm", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ payment_id: pid, payment_method_token, card_last4 }),
          });
          finalPay = cf.payment;
        }
        const pidInput = document.getElementById("saas-payment-id");
        if (pidInput && finalPay) pidInput.value = finalPay.payment_id;
        const pBadge = document.getElementById("saas-payment-badge");
        if (pBadge && finalPay) {
          pBadge.textContent = `Stripe PAID $${Number(finalPay.amount_usd || 0).toLocaleString()}`;
          pBadge.className = "badge badge-gain";
        }
        syncCreateButtonState();
        activateOnboardingTab("tab-onb-account");
      } catch (err) {
        document.getElementById("saas-account-result").textContent = `Stripe payment failed: ${err.message}`;
      }
    });
  }
  document.getElementById("btn-create-account").addEventListener("click", async () => {
    const org_name = document.getElementById("saas-org-name").value || "Acme Corp";
    const admin_email = document.getElementById("saas-admin-email").value || "ops@acme.io";
    const control_center_url = document.getElementById("saas-cc-url").value || "http://127.0.0.1:3100";
    const tier = document.getElementById("saas-tier").value;
    const billing_cycle = (document.getElementById("saas-billing-cycle") || {}).value || "monthly";
    const payment_id = ((document.getElementById("saas-payment-id") || {}).value || "").trim() || null;
    const acceptEl = document.getElementById("saas-accept-compliance");
    const accepted_compliance_version = acceptEl && acceptEl.checked ? "1.0.0" : null;
    try {
      const res = await fetchJson("/api/saas/accounts", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ org_name, admin_email, tier, billing_cycle, control_center_url, accepted_compliance_version, payment_id }),
      });
      document.getElementById("saas-account-result").textContent = JSON.stringify(res, null, 2);
      if (res && res.account && res.account.tenant_id) {
        const subTid = document.getElementById("sub-tenant-id");
        if (subTid) subTid.value = res.account.tenant_id;
      }
      const subs = await fetchJson("/api/saas/subscriptions").catch(() => null);
      if (subs) renderSubscriptions(subs);
    } catch (err) {
      document.getElementById("saas-account-result").textContent = `Onboarding blocked: ${err.message}`;
    }
  });
  const btnSub = document.getElementById("btn-update-subscription");
  if (btnSub) {
    btnSub.addEventListener("click", async () => {
      const tenant_id = document.getElementById("sub-tenant-id").value || "tenant_acme_corp";
      const tier = document.getElementById("sub-tier").value;
      const billing_cycle = document.getElementById("sub-cycle").value;
      const res = await fetchJson("/api/saas/subscriptions", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ tenant_id, tier, billing_cycle }),
      });
      document.getElementById("saas-license-result").textContent = JSON.stringify(res.license || res, null, 2);
      const subs = await fetchJson("/api/saas/subscriptions").catch(() => null);
      if (subs) renderSubscriptions(subs);
    });
  }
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
      : path === "/compare"
      ? "compare"
      : path === "/get-started"
      ? "get-started"
      : path === "/reports/multi-agentic-comparison"
      ? "comparison"
      : path === "/compliance-docs"
      ? "compliance-docs"
      : "showcase";
  setSurface(initialSurface, false);
  refreshAll();
})();
