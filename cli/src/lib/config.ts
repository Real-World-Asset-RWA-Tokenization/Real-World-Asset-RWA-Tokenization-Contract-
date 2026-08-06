import * as fs from 'node:fs';
import * as path from 'node:path';
import { fileURLToPath } from 'node:url';
import { errorMessage } from './errors.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/**
 * Absolute path of the repository root.
 * Works both when running from `src/` (tsx/dev) and from `dist/` (built CLI)
 * because the directory layout mirrors itself one level up.
 */
export const WORKSPACE_ROOT = path.resolve(__dirname, '../../..');

/**
 * Directory where per-network deployment configs are stored.
 * Overridable via the RWA_CONFIG_DIR env var (useful for Docker mounts and tests).
 */
export function configDirFor(root: string = WORKSPACE_ROOT): string {
  const envDir = process.env.RWA_CONFIG_DIR;
  return envDir ? path.resolve(envDir) : path.join(root, '.rwa');
}

export interface DeploymentConfig {
  network: string;
  rpcUrl: string;
  admin?: string;
  tokenName?: string;
  tokenSymbol?: string;
  contracts: Record<string, string>;
  deployedAt?: string;
}

/**
 * Load the deployment config for a given network.
 * @throws with a clear message if the file is missing or malformed.
 */
export function loadDeploymentConfig(
  network: string,
  configDir: string = configDirFor(),
): DeploymentConfig {
  const configPath = path.join(configDir, `deployment-${network}.json`);
  let raw: string;
  try {
    raw = fs.readFileSync(configPath, 'utf-8');
  } catch (err) {
    throw new Error(
      `No deployment config found for network '${network}' (looked for ${configPath}). ` +
        `Run 'rwa-cli deploy' first.`,
      { cause: err },
    );
  }
  try {
    const parsed = JSON.parse(raw) as DeploymentConfig;
    if (!parsed || typeof parsed.contracts !== 'object' || parsed.contracts === null) {
      throw new Error('missing "contracts" object');
    }
    return parsed;
  } catch (err) {
    throw new Error(`Deployment config for '${network}' is malformed: ${errorMessage(err)}`, {
      cause: err,
    });
  }
}

/** Persist a deployment config and return the path it was written to. */
export function saveDeploymentConfig(
  config: DeploymentConfig,
  configDir: string = configDirFor(),
): string {
  fs.mkdirSync(configDir, { recursive: true });
  const configPath = path.join(configDir, `deployment-${config.network}.json`);
  fs.writeFileSync(configPath, `${JSON.stringify(config, null, 2)}\n`);
  return configPath;
}
