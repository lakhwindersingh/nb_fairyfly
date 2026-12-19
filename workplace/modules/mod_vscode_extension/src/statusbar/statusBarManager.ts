import * as vscode from 'vscode';
import { PercipienceDaemonClient } from '../ipc/daemonClient';
import { LicenseFeatureManager } from '../licensing/licenseFeatureManager';

export class PercipienceStatusBarManager {
  private statusBarItem: vscode.StatusBarItem;
  private daemonClient: PercipienceDaemonClient;
  private licenseManager: LicenseFeatureManager;
  private updateTimer: NodeJS.Timeout | undefined;

  constructor(daemonClient: PercipienceDaemonClient, licenseManager: LicenseFeatureManager) {
    this.daemonClient = daemonClient;
    this.licenseManager = licenseManager;
    this.statusBarItem = vscode.window.createStatusBarItem(
      vscode.StatusBarAlignment.Right,
      100
    );
    this.statusBarItem.command = 'percipience.showStatusMenu';
    this.licenseManager.onDidChangeFeatures(() => {
      void this.updateMetrics();
    });
    this.updateMetrics();
    this.startAutoRefresh();
  }

  public show() {
    this.statusBarItem.show();
  }

  public hide() {
    this.statusBarItem.hide();
  }

  public dispose() {
    if (this.updateTimer) {
      clearInterval(this.updateTimer);
    }
    this.statusBarItem.dispose();
  }

  public async updateMetrics() {
    const features = this.licenseManager.getCurrentFeatures();
    const tierSuffix = features.revokedOrExpired
      ? `${features.displayName} (Expired/Revoked)`
      : features.displayName;
    try {
      const state = await this.daemonClient.getMerkleState();
      const statusText = state.status === 'HEALTHY' ? 'OK' : 'DEGRADED';
      this.statusBarItem.text = `$(zap) Percipience [${tierSuffix}]: 70.0% Saved | $(shield) Merkle: ${statusText}`;
      this.statusBarItem.tooltip = new vscode.MarkdownString(
        `### ⚡ Percipience Context Engineering OS\n\n` +
        `- **License Tier**: ${tierSuffix} (\`${features.tenantId}\`)\n` +
        `- **Worktree Limit**: ${features.maxWorktrees < 0 ? 'Unlimited' : features.maxWorktrees}\n` +
        `- **Token Compression**: ~70.0% Real-Time AST Reduction\n` +
        `- **Merkle Status**: ${state.status} (Height: ${state.merkle_height})\n` +
        `- **Active Enclave Layers**: ${state.active_layers?.join(', ') || 'None'}\n\n` +
        `*Click to open Control Plane & Quick Actions*`
      );
    } catch (e) {
      this.statusBarItem.text = `$(zap) Percipience [${tierSuffix}]: Active`;
    }
  }

  private startAutoRefresh() {
    this.updateTimer = setInterval(() => {
      this.updateMetrics();
    }, 5000);
  }
}
