import { runPercipienceCommand } from '../bootstrap/workspaceBootstrapper';

export class PercipienceDaemonClient {
  constructor(private readonly extensionPath?: string) {}

  public async getMerkleState(): Promise<any> {
    const res = await runPercipienceCommand(this.extensionPath, ['audit', '--enforce-merkle-chain']);
    if (res.exitCode === 0) {
      return {
        status: 'HEALTHY',
        output: res.stdout,
        active_layers: ['domain_vscode_plugin', 'domain_intellij_pycharm_plugin']
      };
    }
    return {
      status: 'UNHEALTHY',
      exit_code: res.exitCode,
      error: res.stderr || res.stdout || 'Merkle audit failed',
      active_layers: ['domain_vscode_plugin', 'domain_intellij_pycharm_plugin']
    };
  }

  public async executeWorkflow(workflowId: string): Promise<any> {
    const started = Date.now();
    const res = await runPercipienceCommand(this.extensionPath, ['gate']);
    return {
      workflow_id: workflowId,
      status: res.exitCode === 0 ? 'COMPLETED' : 'FAILED',
      exit_code: res.exitCode,
      stdout: res.stdout,
      stderr: res.stderr,
      execution_ms: Date.now() - started,
      merkle_block_id: 'RP_VSCODE_PLUGIN_001'
    };
  }
}
