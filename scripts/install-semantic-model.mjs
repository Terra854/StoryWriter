/** Explicit installation of one pinned, data-only Model2Vec revision outside StoryWriter.
 * The application and the offline check never acquire weights over the network. */
import { createHash } from 'node:crypto';
import { lstat, mkdir, mkdtemp, open, readFile, realpath, rename, rm } from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import process from 'node:process';
import { fileURLToPath, URL } from 'node:url';

const script = fileURLToPath(import.meta.url);
const root = dirname(dirname(script));
const inventory = JSON.parse(
  await readFile(join(root, 'src-tauri/src/services/search/semantic/artifacts.json'), 'utf8'),
);

/** Match the native reader, including a private override for portable installations. */
export function destination() {
  const override = process.env.STORYWRITER_SEMANTIC_MODEL_DIR;
  const base =
    process.platform === 'win32' ? process.env.LOCALAPPDATA : join(homedir(), '.local', 'share');
  if (!override && !base) throw Error('Choose a local model directory.');
  return override ?? join(base, 'StoryWriter', 'models', 'potion-base-8M', inventory.revision);
}

/** Follow only HTTPS redirects to publisher storage. No credentials or manuscript data are sent. */
async function download(url) {
  const signal = globalThis.AbortSignal.timeout(180000);
  for (let hop = 0; hop < 6; hop++) {
    if (
      url.protocol !== 'https:' ||
      url.username ||
      url.password ||
      url.port ||
      !/(^|\.)(huggingface\.co|hf\.co)$/.test(url.hostname)
    ) {
      throw Error('Unexpected model download host.');
    }
    const response = await globalThis.fetch(url, {
      redirect: 'manual',
      signal,
      credentials: 'omit',
    });
    if (response.status === 200 && response.body) return response.body;
    await response.body?.cancel();
    const location = response.headers.get('location');
    if (response.status < 300 || response.status >= 400 || !location)
      throw Error(`Model download failed (HTTP ${response.status}).`);
    url = new URL(location, url);
  }
  throw Error('Too many redirects during model download.');
}

/** Bound streamed bytes even when an intermediary changes or omits Content-Length. */
async function save(path, stream, expected) {
  const file = await open(path, 'wx', 0o600);
  try {
    let count = 0;
    for await (const chunk of stream) {
      count += chunk.length;
      if (count > expected) throw Error('The model download exceeded its pinned size.');
      await file.writeFile(chunk);
    }
    await file.sync();
  } finally {
    await file.close();
  }
}

/** Verify staged bytes and existing installations identically. Never run model-provided code. */
async function verify(folder, files) {
  if (!(await lstat(folder)).isDirectory()) throw Error('Choose an ordinary model folder.');
  for (const [name, entry] of Object.entries(files)) {
    const path = join(folder, name);
    const info = await lstat(path);
    if (
      !info.isFile() ||
      info.size !== entry.bytes ||
      createHash('sha256')
        .update(await readFile(path))
        .digest('hex') !== entry.sha256
    )
      throw Error(`Model verification failed for ${name}. Keep existing files separate and retry.`);
  }
}

/** Also check the nearest existing ancestor so a junction cannot install weights in the repo. */
async function outsideRepository(folder) {
  let existing = folder;
  while (true) {
    try {
      const physical = await realpath(existing);
      const rel = relative(await realpath(root), physical);
      if (!isAbsolute(rel) && rel !== '..' && !rel.startsWith('..' + sep))
        throw Error('Choose a model folder outside the repository.');
      return;
    } catch (reason) {
      if (reason.code !== 'ENOENT' || existing === dirname(existing)) throw reason;
      existing = dirname(existing);
    }
  }
}

/** The caller may inject inert streams and metadata for deterministic offline tests.
 * Only a complete, verified tree is exposed. Never repair or delete a user's existing folder. */
export async function install(
  folder,
  { check = false, request = download, bundle = inventory } = {},
) {
  if (!isAbsolute(folder) || /^[\\/]{2}/.test(folder))
    throw Error('Choose an absolute local folder.');
  await outsideRepository(folder);
  const existing = await lstat(folder).catch((reason) => {
    if (reason.code !== 'ENOENT') throw reason;
    return null;
  });
  if (existing) return verify(folder, bundle.files);
  if (check) throw Error('Semantic model unavailable. Run the installer with --install.');
  await mkdir(dirname(folder), { recursive: true });
  const stage = await mkdtemp(join(dirname(folder), '.potion-'));
  try {
    for (const [name, entry] of Object.entries(bundle.files)) {
      const url = new URL(
        `https://huggingface.co/${bundle.repository}/resolve/${bundle.revision}/${name}`,
      );
      await save(join(stage, name), await request(url), entry.bytes);
    }
    await verify(stage, bundle.files);
    await rename(stage, folder);
  } catch (reason) {
    await rm(stage, { recursive: true, force: true });
    throw reason;
  }
}

/** No arguments prints guidance. Acquiring weights always requires an explicit switch. */
async function main(args) {
  if (args.length !== 1 || !['--check', '--install'].includes(args[0])) {
    process.stdout.write('node scripts/install-semantic-model.mjs --install | --check\n');
    if (args.length && args[0] !== '--help') process.exitCode = 1;
    return;
  }
  const folder = destination();
  await install(folder, { check: args[0] === '--check' });
  process.stdout.write(
    `Verified ${inventory.repository} (${inventory.license}, ${inventory.revision}) in ${folder}\n`,
  );
}

if (process.argv[1] && resolve(process.argv[1]) === script) {
  main(process.argv.slice(2)).catch((error) => {
    process.stderr.write(error.message + '\n');
    process.exitCode = 1;
  });
}
