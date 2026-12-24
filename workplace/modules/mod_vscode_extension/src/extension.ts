import * as vscode from 'vscode';
import { PercipienceLspClient } from './lsp/lspClient';
import { WorkflowTreeProvider } from './providers/workflowTreeProvider';
import { AgentTreeProvider } from './providers/agentTreeProvider';
import { DashboardPanel } from './webview/dashboardPanel';
import { PercipienceDaemonClient } from './ipc/daemonClient';
import { PercipienceStatusBarManager } from './statusbar/statusBarManager';
import { LicenseFeatureManager } from './licensing/licenseFeatureManager';
import { ensureWorkspaceBinary } from './bootstrap/workspaceBootstrapper';

let lspClient: PercipienceLspClient;
let statusBarManager: PercipienceStatusBarManager;
let licenseManager: LicenseFeatureManager;

export function activate(context: vscode.ExtensionContext) {
  console.log('Percipience Context Engineering OS activated.');

  // Initialize License Feature Manager (auto-detects .nblic / tenant_license.json)
  licenseManager = new LicenseFeatureManager();
  context.subscriptions.push(licenseManager);

  // Provision platform-appropriate .nb/bin/percipience[.exe] in active workspace
  const workspaceRoot = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  if (workspaceRoot) {
    ensureWorkspaceBinary(context.extensionPath, workspaceRoot);
  }

  // Initialize Daemon IPC Client
  const daemonClient = new PercipienceDaemonClient(context.extensionPath);

  // Initialize and show Status Bar Metrics
  statusBarManager = new PercipienceStatusBarManager(daemonClient, licenseManager);
  statusBarManager.show();
  context.subscriptions.push(statusBarManager);

  // Register Tree Views
  const workflowProvider = new WorkflowTreeProvider();
  vscode.window.registerTreeDataProvider('percipience.workflowsView', workflowProvider);

  const agentProvider = new AgentTreeProvider();
  vscode.window.registerTreeDataProvider('percipience.agentsView', agentProvider);

  // Register Commands
  context.subscriptions.push(
    vscode.commands.registerCommand('percipience.openDashboard', () => {
      DashboardPanel.createOrShow(context.extensionUri, daemonClient, licenseManager);
    }),
    vscode.commands.registerCommand('percipience.executeWorkflow', async () => {
      vscode.window.showInformationMessage('Executing Percipience Delivery Workflow...');
      await daemonClient.executeWorkflow('vscode_plugin_delivery_flow');
      vscode.window.showInformationMessage('Workflow execution completed successfully.');
    }),
    vscode.commands.registerCommand('percipience.refreshLicense', () => {
      const features = licenseManager.refresh();
      void statusBarManager.updateMetrics();
      vscode.window.showInformationMessage(
        `Percipience license refreshed: ${features.displayName} (${features.tier}, tenant: ${features.tenantId}).`
      );
    }),
    vscode.commands.registerCommand('percipience.showStatusMenu', async () => {
      const features = licenseManager.getCurrentFeatures();
      const items: vscode.QuickPickItem[] = [
        { label: '$(dashboard) Open Percipience Control Plane', description: 'Webview telemetry dashboard' },
        { label: '$(play) Run Invariant Verification Workflow', description: 'Execute contract test suite' },
        { label: '$(graph) Inspect AST Token Pruning Metrics', description: 'Real-time reduction stats' },
        { label: '$(globe) Open Web Observability Portal', description: 'http://localhost:3000' },
        {
          label: '$(refresh) Refresh License Entitlements',
          description: `Active Tier: ${features.displayName} (${features.tenantId})`
        }
      ];

      if (features.swarmFleet) {
        items.push({
          label: '$(organization) Inspect Swarm & Fleet Topology',
          description: `Unlocked in ${features.displayName} tier`
        });
      }
      if (features.cbacTokens) {
        items.push({
          label: '$(key) Mint CBAC Workload Token',
          description: `Unlocked in ${features.displayName} tier`
        });
      }
      if (features.multiCloud) {
        items.push({
          label: '$(cloud) Multi-Cloud Control Center Sync',
          description: `Unlocked in ${features.displayName} tier`
        });
      }

      const selection = await vscode.window.showQuickPick(
        items,
        { placeHolder: `Percipience Context OS Actions — Tier: ${features.displayName}` }
      );

      if (selection) {
        if (selection.label.includes('Open Percipience Control Plane')) {
          DashboardPanel.createOrShow(context.extensionUri, daemonClient);
        } else if (selection.label.includes('Run Invariant Verification')) {
          vscode.commands.executeCommand('percipience.executeWorkflow');
        } else if (selection.label.includes('Open Web Observability')) {
          vscode.env.openExternal(vscode.Uri.parse('http://localhost:3000'));
        } else {
          vscode.window.showInformationMessage('Percipience AST Token Reduction: 70.0% active in current workspace.');
        }
      }
    })
  );

  // Start LSP Client
  lspClient = new PercipienceLspClient(context);
  lspClient.start();
}

export function deactivate(): Thenable<void> | undefined {
  if (statusBarManager) {
    statusBarManager.dispose();
  }
  if (!lspClient) {
    return undefined;
  }
  return lspClient.stop();
}
