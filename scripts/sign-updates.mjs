// Run only on main in the protected release job. The build jobs have no signing credentials.
import { readFileSync, readdirSync, writeFileSync, lstatSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

const version = JSON.parse(readFileSync('package.json', 'utf8')).version;
const tag = 'v' + version;
if (!/^\d+\.\d+\.\d+$/.test(version) || process.env.TAG !== tag) {
  throw new Error('Expected the current stable release');
}
const repo = 'LINDECKER-Charles/nexus-stats-desktop';
if (process.env.GITHUB_REPOSITORY !== repo || process.env.GITHUB_REF !== 'refs/heads/main') {
  throw new Error('Only main can sign updates');
}
const privateKey = process.env.TAURI_SIGNING_PRIVATE_KEY;
delete process.env.TAURI_SIGNING_PRIVATE_KEY;
if (!privateKey) throw new Error('Missing signing key');
const dir = 'dist';
const files = readdirSync(dir);
const platforms = {};
function add(extension, targets) {
  const matches = files.filter((name) => name.endsWith(extension));
  if (matches.length !== 1) throw new Error('Expected one ' + extension + ' bundle');
  const [name] = matches;
  const path = join(dir, name);
  if (
    !/^Nexus\.Stats\.Desktop[-_.a-zA-Z0-9]+$/.test(name) ||
    !name.includes(version) ||
    !lstatSync(path).isFile()
  ) {
    throw new Error('Unexpected artifact name');
  }
  const signed = spawnSync(
    process.execPath,
    ['node_modules/@tauri-apps/cli/tauri.js', 'signer', 'sign', '--app-version', version, path],
    {
      stdio: 'ignore',
      env: {
        PATH: process.env.PATH,
        HOME: process.env.HOME,
        TAURI_SIGNING_PRIVATE_KEY: privateKey,
        TAURI_SIGNING_PRIVATE_KEY_PASSWORD: '',
        CI: 'true',
      },
    },
  );
  if (signed.status !== 0) throw new Error('Updater signing failed for ' + extension);
  const signature = readFileSync(path + '.sig', 'utf8').trim();
  const comment = Buffer.from(signature, 'base64').toString('utf8').split('\n')[2];
  if (!comment?.startsWith('trusted comment:') || !comment.includes('version:' + version)) {
    throw new Error('Missing signed version');
  }
  for (const target of targets) {
    platforms[target] = {
      url: 'https://github.com/' + repo + '/releases/download/' + tag + '/' + name,
      signature,
    };
  }
}

add('.exe', ['windows-x86_64-nsis', 'windows-x86_64']);
add('.AppImage', ['linux-x86_64-appimage', 'linux-x86_64']);
add('.deb', ['linux-x86_64-deb']);
add('.rpm', ['linux-x86_64-rpm']);
if (process.env.SKIP_MACOS !== 'true')
  add('.app.tar.gz', [
    'darwin-aarch64-app',
    'darwin-x86_64-app',
    'darwin-aarch64',
    'darwin-x86_64',
  ]);
const manifest = { version, pub_date: new Date().toISOString(), platforms };
writeFileSync(join(dir, 'latest.json'), JSON.stringify(manifest, null, 2) + '\n');
