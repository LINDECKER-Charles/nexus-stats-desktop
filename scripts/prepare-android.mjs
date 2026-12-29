// Tauri regenerates the Gradle project. Keep the application-specific changes here.
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';

const app = 'src-tauri/gen/android/app';
const src = app + '/src/main';
const credentials = src + '/java/io/nexusstats/credentials';
mkdirSync(credentials, { recursive: true });
copyFileSync('src-tauri/src/android/CredentialStore.kt', credentials + '/CredentialStore.kt');

const manifest = src + '/AndroidManifest.xml';
const xml = readFileSync(manifest, 'utf8');
if (!xml.includes('android:allowBackup="false"')) {
  if (!xml.includes('<application') || xml.includes('android:allowBackup=')) {
    throw new Error('Review Android backup settings');
  }
  writeFileSync(manifest, xml.replace('<application', '<application android:allowBackup="false"'));
}

// The plugin manager looks up the class and its commands by name.
writeFileSync(
  app + '/credentials.pro',
  '-keep class io.nexusstats.credentials.CredentialStore { *; }\n',
);

// Cargo inherits its version from the workspace. Do not let Gradle fall back to 1.0.
const { version } = JSON.parse(readFileSync('package.json', 'utf8'));
if (!/^\d{1,3}\.\d{1,3}\.\d{1,3}$/.test(version)) throw new Error('Unsupported APK version');
const [major, minor, patch] = version.split('.').map(Number);
const code = major * 1_000_000 + minor * 1_000 + patch;
writeFileSync(
  app + '/tauri.properties',
  `tauri.android.versionCode=${code}\ntauri.android.versionName=${version}\n`,
);

// The webview has a dark background even when Android uses its light theme.
const activity = src + '/java/io/github/lindeckercharles/nexusstats/MainActivity.kt';
const kotlin = readFileSync(activity, 'utf8');
const dark = 'androidx.activity.SystemBarStyle.dark(android.graphics.Color.TRANSPARENT)';
const styled = kotlin.replace(
  'enableEdgeToEdge()',
  'enableEdgeToEdge(statusBarStyle = ' + dark + ', navigationBarStyle = ' + dark + ')',
);
if (!styled.includes(dark)) throw new Error('Review Android system bars');
writeFileSync(activity, styled);
