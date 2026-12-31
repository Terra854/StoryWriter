// Validate source identity and build a host-native preview. No signing, upload or installation.
import { Buffer } from 'node:buffer';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { createReadStream, lstatSync, readFileSync, readdirSync, writeFileSync, renameSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';
import process from 'node:process';
import { fileURLToPath, URL } from 'node:url';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('../', import.meta.url));
const crate = 'storytelling-ai-canvas';
const read = (path) => readFileSync(path, 'utf8');
const json = (path) => JSON.parse(read(path));

/** The stable crate, OS identifier and Debian package are separate from the display name. */
export function checkSource(base = root) {
  const native = join(base, 'src-tauri');
  const pkg = json(join(base, 'package.json'));
  const lock = json(join(base, 'package-lock.json'));
  const config = json(join(native, 'tauri.conf.json'));
  const windows = json(join(native, 'tauri.windows.conf.json'));
  const linux = json(join(native, 'tauri.linux.conf.json'));
  const cargo = read(join(native, 'Cargo.toml')).split(/^\[/m).find((part) => part.startsWith('package]'));
  const entry = read(join(native, 'Cargo.lock')).split('[[package]]').find((part) =>
    part.includes('name = "' + crate + '"'));
  const version = pkg.version;
  assert.match(version, /^\d+\.\d+\.\d+$/);
  for (const item of [pkg, lock, lock.packages['']]) {
    assert.equal(item.name, crate);
    assert.equal(item.version, version);
  }
  for (const item of [cargo, entry]) {
    assert.equal(item?.match(/^name = "([^"]+)"/m)?.[1], crate);
    assert.equal(item?.match(/^version = "([^"]+)"/m)?.[1], version);
  }
  assert.equal(config.version, version);
  assert.equal(config.productName, 'StoryWriter');
  assert.equal(config.identifier, 'com.terra854.' + crate);
  assert.equal(config.app.windows[0].title, config.productName);
  assert.equal(config.build.frontendDist, '../dist');
  assert.equal(config.build.beforeBuildCommand, 'npm run build && node scripts/desktop-release.mjs assets');
  assert.ok(config.bundle.active && config.app.security.csp, 'Missing bundle or production policy');
  assert.deepEqual(windows.bundle.targets, ['nsis']);
  assert.equal(windows.bundle.windows.nsis.installMode, 'currentUser');
  assert.equal(windows.bundle.windows.allowDowngrades, false);
  assert.deepEqual(linux.bundle.targets, ['deb']);
  assert.equal(linux.productName, crate);
  for (const platform of [linux, windows]) {
    assert.equal(platform.identifier ?? config.identifier, config.identifier);
    assert.equal(platform.version ?? version, version);
    assert.ok(!platform.build && !platform.app, 'Review platform-specific application overrides');
  }
  for (const bundle of [config.bundle, linux.bundle, windows.bundle]) {
    assert.ok(!bundle.resources && !bundle.externalBin, 'Unexpected native payload');
  }
  for (const path of config.bundle.icon) assert.ok(lstatSync(join(native, path)).isFile());
  assert.match(read(join(base, 'index.html')), /<title>StoryWriter<\/title>/);
  assert.deepEqual(readdirSync(join(base, 'public')).sort(), ['libertinus-notice.txt', 'storywriter.svg']);
  return version;
}

/** A stale map, unrelated public asset or missing worker must stop packaging. */
export function checkAssets(dist) {
  assert.deepEqual(readdirSync(dist).sort(), ['assets', 'index.html', 'libertinus-notice.txt', 'storywriter.svg']);
  for (const name of readdirSync(dist)) {
    const stat = lstatSync(join(dist, name));
    assert.ok(name === 'assets' ? stat.isDirectory() : stat.isFile() && stat.size > 0);
  }
  const assets = join(dist, 'assets');
  const files = readdirSync(assets);
  for (const name of files) {
    const stat = lstatSync(join(assets, name));
    assert.ok(stat.isFile() && stat.size > 0, 'Invalid web asset');
    assert.match(name, /^(?:index|window|pdf|pdf\.worker\.min|craft\.worker|world-usage\.worker)-[\w-]+\.(?:m?js|css)$/);
  }
  for (const prefix of ['index-', 'pdf.worker.min-', 'craft.worker-', 'world-usage.worker-']) {
    assert.ok(files.some((name) => name.startsWith(prefix) && /\.m?js$/.test(name)), 'Missing ' + prefix);
  }
  const html = read(join(dist, 'index.html'));
  for (const ext of ['.js', '.css']) {
    assert.ok(files.some((name) => name.endsWith(ext) && html.includes('/assets/' + name)), 'Missing entry ' + ext);
  }
}

/** Use exact host paths. Never pick the first old installer in a bundle directory. */
export function outputs(base, version, platform = process.platform, arch = process.arch) {
  const win = platform === 'win32';
  assert.ok(win || platform === 'linux', 'Only Windows and Linux preview packages are configured');
  assert.ok(arch === 'x64' || arch === 'arm64', 'Unsupported architecture');
  const target = join(base, 'src-tauri', 'target', 'release');
  const directory = join(target, 'bundle', win ? 'nsis' : 'deb');
  const file = win ? 'StoryWriter_' + version + '_' + arch + '-setup.exe' :
    crate + '_' + version + '_' + (arch === 'x64' ? 'amd64' : arch) + '.deb';
  return {
    version, platform, arch,
    installer: join(directory, file),
    binary: join(target, crate + (win ? '.exe' : '')),
    manifest: join(directory, 'release-manifest.json'),
  };
}

/** Record only file names, lengths and checksums. Never collect local paths or command output. */
async function describe(path) {
  const stat = lstatSync(path);
  assert.ok(stat.isFile() && stat.size > 0, 'Expected a nonempty release file');
  const hash = createHash('sha256');
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return { name: basename(path), bytes: stat.size, sha256: hash.digest('hex') };
}

/** A previous successful package cannot satisfy a later no-op or failed build. */
export async function inventory(paths, started = 0) {
  const { platform, arch, version, installer, binary } = paths;
  assert.ok(lstatSync(installer).mtimeMs >= started, 'Stale installer');
  return { version, platform, arch, files: await Promise.all([installer, binary].map(describe)) };
}

/** Compare against the expected paths even if the manifest has been edited. */
export async function verifyInventory(paths) {
  assert.deepEqual(json(paths.manifest), await inventory(paths), 'Release files differ from manifest');
}

/** Tauri marks the packaged copy as NSIS and restores the standalone file afterwards.
 * Verify every byte against that single expected substitution, entirely in memory. */
export function verifyWindowsPayload(standalone, installed) {
  const marker = Buffer.from('__TAURI_BUNDLE_TYPE_VAR_UNK');
  const position = standalone.indexOf(marker);
  assert.ok(position >= 0 && position === standalone.lastIndexOf(marker), 'Unknown Tauri bundle marker');
  const expected = Buffer.from(standalone);
  expected.write('NSS', position + marker.length - 3, 'ascii');
  assert.ok(expected.equals(installed), 'Unexpected installed application bytes');
}

/** Read native metadata without running the new executable or extracting an installer. */
function inspect(paths) {
  if (paths.platform === 'win32') {
    const probe = '(Get-Item -LiteralPath $env:SW_PREVIEW_FILE).VersionInfo | Select-Object ProductVersion,ProductName | ConvertTo-Json -Compress';
    for (const file of [paths.binary, paths.installer]) {
      const info = JSON.parse(execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', probe], {
        env: { ...process.env, SW_PREVIEW_FILE: file }, encoding: 'utf8',
      }));
      assert.equal(info.ProductName, 'StoryWriter');
      assert.ok([paths.version, paths.version + '.0'].includes(info.ProductVersion), 'Unexpected PE version');
    }
  } else {
    const field = (key) => execFileSync('dpkg-deb', ['-f', paths.installer, key], { encoding: 'utf8' }).trim();
    assert.equal(field('Package'), crate);
    assert.equal(field('Version'), paths.version);
    assert.equal(field('Architecture'), paths.arch === 'x64' ? 'amd64' : 'arm64');
    const listing = execFileSync('dpkg-deb', ['-c', paths.installer], { encoding: 'utf8' });
    assert.match(listing, /\/usr\/bin\/storytelling-ai-canvas$/m);
    assert.match(listing, /\/usr\/share\/applications\/[^/\n]+\.desktop$/m);
    assert.match(listing, /\/usr\/share\/icons\/[^\n]+\.png$/m);
    assert.doesNotMatch(listing, /\.(?:gguf|jsonl|pdb|map|pem|key|md)$/im);
  }
}

/** Pass arguments directly to the locked local CLI. Leave prior manifests alone on build failure. */
async function run(mode) {
  const version = checkSource();
  if (mode === 'source') return;
  // Tauri runs this immediately after Vite, before embedding the web distribution.
  if (mode === 'assets') return checkAssets(join(root, 'dist'));
  const paths = outputs(root, version);
  if (mode === 'build') {
    assert.ok(!process.env.CARGO_TARGET_DIR && !process.env.CARGO_BUILD_TARGET,
      'Use the default host target directory for preview packaging');
    const started = Date.now();
    execFileSync(process.execPath, [join(root, 'node_modules/@tauri-apps/cli/tauri.js'),
      'build', '--ci', '--no-sign', '--', '--locked'], { cwd: root, stdio: 'inherit' });
    checkAssets(join(root, 'dist'));
    const record = await inventory(paths, started);
    inspect(paths);
    const temp = paths.manifest + '.' + process.pid + '.tmp';
    writeFileSync(temp, JSON.stringify(record, null, 2) + '\n', { flag: 'wx' });
    renameSync(temp, paths.manifest);
  } else {
    assert.ok(mode === 'verify' || mode === 'installed');
    inspect(paths);
  }
  await verifyInventory(paths);
  if (mode === 'installed') {
    assert.equal(paths.platform, 'win32');
    const installed = process.argv[3];
    assert.ok(installed && lstatSync(installed).isFile());
    assert.equal(lstatSync(installed).size, lstatSync(paths.binary).size);
    verifyWindowsPayload(readFileSync(paths.binary), readFileSync(installed));
  }
  process.stdout.write('Verified local preview files against ' + paths.manifest + '\n');
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await run(process.argv[2]);
}
