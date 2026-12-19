import * as fs from 'fs';
import * as path from 'path';
import * as vscode from 'vscode';

export type LicenseTierId = 'plan_free' | 'plan_team' | 'plan_business' | 'plan_enterprise';

export interface LicenseFeatureSet {
  tier: LicenseTierId;
  displayName: string;
  tenantId: string;
  licenseId: string;
  maxWorktrees: number; // -1 denotes unlimited
  customAgents: boolean;
  sealedNbpack: boolean;
  multiCloud: boolean;
  swarmFleet: boolean;
  cbacTokens: boolean;
  revokedOrExpired: boolean;
  sourcePath?: string;
}

interface RawLicensePayload {
  tier?: string;
  tenant_id?: string;
  license_id?: string;
  revoked?: boolean;
  expires_at?: string;
}

const DEFAULT_FREE_FEATURES: LicenseFeatureSet = {
  tier: 'plan_free',
  displayName: 'Free',
  tenantId: 'local_unlicensed',
  licenseId: 'none',
  maxWorktrees: 1,
  customAgents: false,
  sealedNbpack: false,
  multiCloud: false,
  swarmFleet: false,
  cbacTokens: false,
  revokedOrExpired: false
};

/**
 * Resolves the active `.nblic` / `tenant_license.json` license for the workspace,
 * computes the tier feature matrix, and synchronizes VS Code context keys.
 */
export class LicenseFeatureManager implements vscode.Disposable {
  private currentFeatures: LicenseFeatureSet = { ...DEFAULT_FREE_FEATURES };
  private readonly watchers: vscode.FileSystemWatcher[] = [];
  private readonly onDidChangeEmitter = new vscode.EventEmitter<LicenseFeatureSet>();
  public readonly onDidChangeFeatures = this.onDidChangeEmitter.event;

  constructor() {
    this.refresh();
    this.registerWatchers();
  }

  public getCurrentFeatures(): LicenseFeatureSet {
    return this.currentFeatures;
  }

  public isFeatureEnabled(
    featureKey: 'custom_agents' | 'sealed_nbpack' | 'multi_cloud' | 'swarm_fleet' | 'cbac_tokens'
  ): boolean {
    switch (featureKey) {
      case 'custom_agents':
        return this.currentFeatures.customAgents;
      case 'sealed_nbpack':
        return this.currentFeatures.sealedNbpack;
      case 'multi_cloud':
        return this.currentFeatures.multiCloud;
      case 'swarm_fleet':
        return this.currentFeatures.swarmFleet;
      case 'cbac_tokens':
        return this.currentFeatures.cbacTokens;
    }
  }

  public refresh(): LicenseFeatureSet {
    const resolved = this.resolveForWorkspace();
    this.currentFeatures = resolved;
    this.syncContextKeys(resolved);
    this.onDidChangeEmitter.fire(resolved);
    return resolved;
  }

  private resolveForWorkspace(): LicenseFeatureSet {
    const folders = vscode.workspace.workspaceFolders;
    if (!folders || folders.length === 0) {
      return { ...DEFAULT_FREE_FEATURES };
    }

    for (const folder of folders) {
      const root = folder.uri.fsPath;
      const candidate = this.findLicenseFile(root);
      if (candidate) {
        try {
          const raw = fs.readFileSync(candidate, 'utf8');
          return LicenseFeatureManager.parseLicenseJson(raw, candidate);
        } catch {
          // Fall through to next workspace or default free tier
        }
      }
    }

    return { ...DEFAULT_FREE_FEATURES };
  }

  private findLicenseFile(rootDir: string): string | undefined {
    const keysDir = path.join(rootDir, '.nb', 'keys');
    if (fs.existsSync(keysDir) && fs.statSync(keysDir).isDirectory()) {
      const nblicFiles = fs
        .readdirSync(keysDir)
        .filter((f) => f.endsWith('.nblic'))
        .sort();
      if (nblicFiles.length > 0) {
        return path.join(keysDir, nblicFiles[0]);
      }
    }

    const candidates = [
      path.join(rootDir, 'tenant_license.nblic'),
      path.join(rootDir, '.nb', 'tenant_license.json'),
      path.join(rootDir, 'tenant_license.json'),
      path.join(rootDir, '.percipience_license.json')
    ];

    for (const candidate of candidates) {
      if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) {
        return candidate;
      }
    }
    return undefined;
  }

  public static parseLicenseJson(rawJson: string, sourcePath?: string): LicenseFeatureSet {
    let parsed: RawLicensePayload;
    try {
      parsed = JSON.parse(rawJson) as RawLicensePayload;
    } catch {
      return { ...DEFAULT_FREE_FEATURES, sourcePath };
    }

    const tierId = LicenseFeatureManager.normalizeTier(parsed.tier);
    const tenantId = parsed.tenant_id || 'local_unlicensed';
    const licenseId = parsed.license_id || 'none';
    const revoked = parsed.revoked === true;
    const expired = LicenseFeatureManager.isExpired(parsed.expires_at);

    if (revoked || expired) {
      return {
        ...LicenseFeatureManager.featuresForTier('plan_free', tenantId, licenseId, sourcePath),
        revokedOrExpired: true
      };
    }

    return LicenseFeatureManager.featuresForTier(tierId, tenantId, licenseId, sourcePath);
  }

  private static normalizeTier(raw?: string): LicenseTierId {
    switch ((raw || '').trim().toLowerCase()) {
      case 'plan_team':
      case 'team':
        return 'plan_team';
      case 'plan_business':
      case 'business':
        return 'plan_business';
      case 'plan_enterprise':
      case 'enterprise':
        return 'plan_enterprise';
      default:
        return 'plan_free';
    }
  }

  private static isExpired(expiresAt?: string): boolean {
    if (!expiresAt) {
      return false;
    }
    const ts = Date.parse(expiresAt);
    if (Number.isNaN(ts)) {
      return false;
    }
    return ts <= Date.now();
  }

  public static featuresForTier(
    tier: LicenseTierId,
    tenantId: string,
    licenseId: string,
    sourcePath?: string
  ): LicenseFeatureSet {
    switch (tier) {
      case 'plan_team':
        return {
          tier,
          displayName: 'Team',
          tenantId,
          licenseId,
          maxWorktrees: 5,
          customAgents: true,
          sealedNbpack: false,
          multiCloud: false,
          swarmFleet: true,
          cbacTokens: false,
          revokedOrExpired: false,
          sourcePath
        };
      case 'plan_business':
        return {
          tier,
          displayName: 'Business',
          tenantId,
          licenseId,
          maxWorktrees: 25,
          customAgents: true,
          sealedNbpack: true,
          multiCloud: false,
          swarmFleet: true,
          cbacTokens: true,
          revokedOrExpired: false,
          sourcePath
        };
      case 'plan_enterprise':
        return {
          tier,
          displayName: 'Enterprise',
          tenantId,
          licenseId,
          maxWorktrees: -1,
          customAgents: true,
          sealedNbpack: true,
          multiCloud: true,
          swarmFleet: true,
          cbacTokens: true,
          revokedOrExpired: false,
          sourcePath
        };
      case 'plan_free':
      default:
        return {
          ...DEFAULT_FREE_FEATURES,
          tenantId,
          licenseId,
          sourcePath
        };
    }
  }

  private syncContextKeys(features: LicenseFeatureSet): void {
    void vscode.commands.executeCommand('setContext', 'percipience.tier', features.tier);
    void vscode.commands.executeCommand('setContext', 'percipience.feature.customAgents', features.customAgents);
    void vscode.commands.executeCommand('setContext', 'percipience.feature.swarmFleet', features.swarmFleet);
    void vscode.commands.executeCommand('setContext', 'percipience.feature.cbacTokens', features.cbacTokens);
    void vscode.commands.executeCommand('setContext', 'percipience.feature.sealedNbpack', features.sealedNbpack);
    void vscode.commands.executeCommand('setContext', 'percipience.feature.multiCloud', features.multiCloud);
  }

  private registerWatchers(): void {
    const patterns = [
      '**/.nb/keys/*.nblic',
      '**/tenant_license.nblic',
      '**/.nb/tenant_license.json',
      '**/tenant_license.json',
      '**/.percipience_license.json'
    ];
    for (const pattern of patterns) {
      const watcher = vscode.workspace.createFileSystemWatcher(pattern);
      watcher.onDidCreate(() => this.refresh());
      watcher.onDidChange(() => this.refresh());
      watcher.onDidDelete(() => this.refresh());
      this.watchers.push(watcher);
    }
  }

  public dispose(): void {
    for (const watcher of this.watchers) {
      watcher.dispose();
    }
    this.onDidChangeEmitter.dispose();
  }
}
