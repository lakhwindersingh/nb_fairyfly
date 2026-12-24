import * as crypto from 'crypto';
import * as fs from 'fs';
import * as path from 'path';
import * as vscode from 'vscode';
import { execFile } from 'child_process';
import { promisify } from 'util';

const execFileAsync = promisify(execFile);

export function isWindows(): boolean {
  return process.platform === 'win32';
}

export function detectPlatformKey(): string {
  const arch = process.arch === 'arm64' ? 'arm64' : 'x64';
  if (process.platform === 'win32') {
    return `windows-${arch}`;
  }
  if (process.platform === 'darwin') {
    return `darwin-${arch}`;
  }
  return `linux-${arch}`;
}

export function binaryRelativePath(): string {
  return isWindows() ? path.join('.nb', 'bin', 'percipience.exe') : path.join('.nb', 'bin', 'percipience');
}

function fileSha256(filePath: string): string {
  const hash = crypto.createHash('sha256');
  hash.update(fs.readFileSync(filePath));
  return hash.digest('hex');
}

/**
 * Ensures `.nb/bin/percipience[.exe]` is provisioned and kept up-to-date in the
 * active workspace from `percipience_runtime/bin/platforms/<platformKey>/`.
 */
export function ensureWorkspaceBinary(extensionPath: string, workspaceRoot: string): string | null {
  const destBin = path.join(workspaceRoot, binaryRelativePath());
  const platformKey = detectPlatformKey();
  const exeName = isWindows() ? 'percipience.exe' : 'percipience';
  const candidates = [
    path.join(extensionPath, 'percipience_runtime', 'bin', 'platforms', platformKey, exeName),
    ...(isWindows() ? [] : [path.join(extensionPath, 'percipience_runtime', 'bin', exeName)]),
  ];

  const srcBin = candidates.find((c) => fs.existsSync(c));
  if (!srcBin) {
    return fs.existsSync(destBin) ? destBin : null;
  }

  const needsWrite = !fs.existsSync(destBin) || fileSha256(destBin) !== fileSha256(srcBin);
  if (needsWrite) {
    fs.mkdirSync(path.dirname(destBin), { recursive: true });
    fs.copyFileSync(srcBin, destBin);
  }
  if (!isWindows()) {
    try {
      fs.chmodSync(destBin, 0o755);
    } catch {
      // ignore chmod errors on read-only mounts
    }
  }
  return destBin;
}

export async function runPercipienceCommand(
  extensionPath: string | undefined,
  args: string[]
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const workspaceRoot = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  if (!workspaceRoot) {
    return { exitCode: 1, stdout: '', stderr: 'No workspace folder open' };
  }

  let binPath = path.join(workspaceRoot, binaryRelativePath());
  if (extensionPath) {
    const provisioned = ensureWorkspaceBinary(extensionPath, workspaceRoot);
    if (provisioned) {
      binPath = provisioned;
    }
  }

  if (!fs.existsSync(binPath)) {
    return { exitCode: 1, stdout: '', stderr: `Percipience binary not found at ${binPath}` };
  }

  try {
    const { stdout, stderr } = await execFileAsync(binPath, args, {
      cwd: workspaceRoot,
      env: {
        ...process.env,
        PERCIPIENCE_ROOT: workspaceRoot,
        PERCIPIENCE_CLI_HEADLESS: '1',
      },
    });
    return { exitCode: 0, stdout: stdout.trim(), stderr: stderr.trim() };
  } catch (err: any) {
    return {
      exitCode: typeof err?.code === 'number' ? err.code : 1,
      stdout: (err?.stdout || '').toString().trim(),
      stderr: (err?.stderr || err?.message || 'Execution failed').toString().trim(),
    };
  }
}
