/** Explicit foreground launcher for an installed llama.cpp server and local GGUF.
 * Check mode never starts a process or contacts a service. No app settings are changed. */
import { Buffer } from 'node:buffer';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { createReadStream } from 'node:fs';
import { open, readFile, stat } from 'node:fs/promises';
import { get } from 'node:http';
import { createServer } from 'node:net';
import { basename, dirname, isAbsolute, normalize, resolve } from 'node:path';
import process from 'node:process';
import { clearTimeout, setTimeout } from 'node:timers';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const host = '127.0.0.1';
const usage =
  'node scripts/local-model.mjs check|start --server PATH --weights PATH [--manifest PATH] [--port 8080] [--alias storywriter-gemma4-12b] [--context 32768]';

/** Keep diagnostics independent of local paths, credentials and service responses. */
function requireValue(valid, message) {
  if (!valid) throw new Error(message);
}

/** Reject accidental shell options, network paths and non-files before any launch. */
async function localFile(path, kind) {
  requireValue(
    path && isAbsolute(path) && !/^[\\/]{2}/.test(path),
    `Choose an absolute local ${kind} path.`,
  );
  const file = await stat(path).catch(() => null);
  requireValue(file?.isFile() && file.size, `Choose an existing nonempty ${kind} file.`);
  return file.size;
}

/** Catch a mislabeled download or a Git LFS pointer without loading the weights into RAM.
 * The signature is a format check only. The optional manifest verifies the whole file. */
async function checkHeader(path) {
  const file = await open(path, 'r');
  try {
    const header = Buffer.alloc(4);
    await file.read(header, 0, header.length, 0);
    requireValue(header.toString('latin1') === 'GGUF', 'The selected weights lack a GGUF header.');
  } finally {
    await file.close();
  }
}

/** Check the same private reference file used by the live harness, without inferring
 * identity from an endpoint. Hash large models as a stream. */
async function verifyManifest(path, config) {
  const size = await localFile(path, 'manifest');
  requireValue(size <= 65536, 'The reference manifest exceeds 64 KiB.');
  const m = JSON.parse((await readFile(path, 'utf8')).replace(/^\uFEFF/, ''));
  requireValue(
    m?.schema_version === 1 &&
      m.runtime === 'llama.cpp' &&
      typeof m.base_url === 'string' &&
      m.base_url.replace(/\/$/, '') === config.base &&
      m.model_alias === config.alias &&
      m.filename === basename(config.weights) &&
      m.context_per_slot === config.context &&
      m.total_slots === 1 &&
      typeof m.revision === 'string' &&
      /^[0-9a-f]{40}$/i.test(m.revision) &&
      typeof m.sha256 === 'string' &&
      /^[0-9a-f]{64}$/i.test(m.sha256) &&
      [m.build_info, m.repository, m.quantization].every(
        (field) => typeof field === 'string' && field.trim(),
      ),
    'Reference manifest does not match this single-slot configuration.',
  );
  const hash = createHash('sha256');
  for await (const data of createReadStream(config.weights)) hash.update(data);
  requireValue(
    hash.digest('hex') === m.sha256.toLowerCase(),
    'Model checksum mismatch. Check the selected weights.',
  );
  return m.build_info;
}

/** Parse only the documented launch choices. Never accept an arbitrary host or server flags. */
export async function prepare(args) {
  const [mode, ...rest] = args;
  requireValue(mode === 'check' || mode === 'start', usage);
  const { values } = parseArgs({
    args: rest,
    options: {
      server: { type: 'string' },
      weights: { type: 'string' },
      manifest: { type: 'string' },
      port: { type: 'string', default: '8080' },
      alias: { type: 'string', default: 'storywriter-gemma4-12b' },
      context: { type: 'string', default: '32768' },
    },
  });
  const { server, weights, alias, manifest } = values;
  const port = Number(values.port);
  const context = Number(values.context);
  requireValue(
    /^\d+$/.test(values.port) && port >= 1 && port <= 65535,
    'Choose a port from 1 through 65535.',
  );
  requireValue(
    /^\d+$/.test(values.context) && context >= 1024 && context <= 2147483647,
    'Choose a context of at least 1024 tokens.',
  );
  requireValue(/^[a-z0-9][a-z0-9._/-]{0,127}$/i.test(alias), 'Choose a simple model alias.');
  await localFile(server, 'server');
  await localFile(weights, 'model');
  requireValue(
    /^llama-server(\.exe)?$/i.test(basename(server)),
    'Select the llama-server executable.',
  );
  requireValue(/\.gguf$/i.test(weights), 'Select local GGUF weights.');
  await checkHeader(weights);
  const config = { mode, server, weights, alias, port, context, base: `http://${host}:${port}/v1` };
  if (manifest !== undefined) config.build = await verifyManifest(manifest, config);
  return config;
}

/** A pre-existing listener is never adopted or stopped, even if it serves the expected model. */
function checkPort(port) {
  return new Promise((ok, fail) => {
    const probe = createServer();
    probe.once('error', () =>
      fail(
        new Error(
          'Loopback port unavailable. Stop the existing server yourself or choose another port.',
        ),
      ),
    );
    probe.listen({ host, port, exclusive: true }, () => probe.close(ok));
  });
}

/** An explicit start may inspect only bounded loopback metadata. Never follow redirects,
 * use proxy settings or send prompts. Connection refusal and HTTP 503 mean loading. */
function properties(port, signal) {
  return new Promise((ok, fail) => {
    const request = get(
      { hostname: host, port, path: '/props', agent: false, signal },
      (response) => {
        if (response.statusCode !== 200) {
          response.destroy();
          if (response.statusCode === 503) ok(null);
          else fail(new Error('Server rejected the local readiness check.'));
          return;
        }
        let size = 0;
        const chunks = [];
        response.on('error', () => ok(null));
        response.on('data', (chunk) => {
          size += chunk.length;
          if (size > 2 * 1024 * 1024) {
            fail(new Error('Server returned too much metadata.'));
            response.destroy();
          } else chunks.push(chunk);
        });
        response.on('end', () => {
          try {
            ok(JSON.parse(Buffer.concat(chunks).toString()));
          } catch {
            fail(new Error('Server metadata was unreadable.'));
          }
        });
      },
    );
    request.on('error', () => ok(null));
  });
}

/** Pin the same loopback-only, single-slot reference options as the manual Gemma command. */
export function serverArgs(config) {
  return [
    '-m',
    config.weights,
    '--host',
    host,
    '--port',
    String(config.port),
    '--alias',
    config.alias,
    '--ctx-size',
    String(config.context),
    '--parallel',
    '1',
    '--gpu-layers',
    'all',
    '--flash-attn',
    'on',
    '--offline',
    '--reasoning',
    'off',
    '--no-context-shift',
    '--no-mmproj',
    '--no-ui',
    '--no-slots',
    '--metrics',
    '--cors-origins',
    'localhost',
    '--cache-ram',
    '0',
    '--no-cache-idle-slots',
  ];
}

/** Avoid inherited llama.cpp options and credentials, including variables that could
 * redirect requests or load other models. Never pass a pathname through a shell. */
function launch(config) {
  const env = Object.fromEntries(
    Object.entries(process.env).filter(([name]) =>
      /^(PATH|HOME|USERPROFILE|SYSTEMROOT|WINDIR|TEMP|TMP|TMPDIR|LD_LIBRARY_PATH|DYLD_LIBRARY_PATH|CUDA_VISIBLE_DEVICES|LANG)$/i.test(
        name,
      ),
    ),
  );
  return spawn(config.server, serverArgs(config), {
    cwd: dirname(config.server),
    env,
    windowsHide: true,
    shell: false,
    stdio: 'ignore',
  });
}

/** Retain the child handle for the full session. A stale or shared PID file could otherwise
 * stop someone else's server. Failure, timeout and Ctrl+C all clean up this child only. */
export async function supervise(
  config,
  {
    available = checkPort,
    start = launch,
    inspect = properties,
    signals = process,
    log = (message) => process.stdout.write(message + '\n'),
    timeout = 180000,
  } = {},
) {
  requireValue(config.mode === 'start', 'Use start to run a server.');
  await available(config.port);
  const child = start(config);
  const controller = new globalThis.AbortController();
  let stopped = false;
  let exited = false;
  const stop = () => {
    stopped = true;
    controller.abort();
  };
  const closed = new Promise((done) => {
    const finish = () => {
      exited = true;
      controller.abort();
      done();
    };
    child.once('exit', finish);
    child.once('error', finish);
  });
  signals.on('SIGINT', stop);
  signals.on('SIGTERM', stop);
  const deadline = setTimeout(() => controller.abort(), timeout);
  try {
    log('Loading local model. Press Ctrl+C to stop.');
    while (!controller.signal.aborted) {
      const props = await inspect(config.port, controller.signal);
      if (controller.signal.aborted) break;
      if (props) {
        requireValue(
          props.model_alias === config.alias &&
            props.total_slots === 1 &&
            props.default_generation_settings?.n_ctx === config.context &&
            typeof props.model_path === 'string' &&
            normalize(props.model_path) === normalize(config.weights) &&
            (!config.build || config.build === props.build_info),
          'Local server identity or capacity differs from the requested settings.',
        );
        clearTimeout(deadline);
        log('Ready. Use the matching profile in StoryWriter. Press Ctrl+C to stop.');
        if (!controller.signal.aborted)
          await new Promise((done) =>
            controller.signal.addEventListener('abort', done, { once: true }),
          );
        break;
      }
      await delay(500, undefined, { signal: controller.signal }).catch(() => {});
    }
    if (!stopped)
      throw new Error(
        exited
          ? 'Server exited. Check the executable, model, available memory and launch flags.'
          : 'Server did not become ready before the startup timeout.',
      );
  } finally {
    clearTimeout(deadline);
    controller.abort();
    if (!exited) {
      child.kill('SIGTERM');
      const force = setTimeout(() => {
        if (!exited) child.kill('SIGKILL');
      }, 5000);
      await closed;
      clearTimeout(force);
    }
    signals.off('SIGINT', stop);
    signals.off('SIGTERM', stop);
  }
}

/** Keep help and check modes entirely offline, even when a server is already running. */
async function main(args) {
  if (!args.length || args[0] === '--help') return process.stdout.write(usage + '\n');
  const config = await prepare(args);
  process.stdout.write(
    `${config.base} · ${config.alias} · ${config.context} tokens · ${config.build ? 'model checksum verified' : 'checksum unchecked'}\n`,
  );
  if (config.mode === 'start') await supervise(config);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch((error) => {
    process.stderr.write(
      (error.code || error instanceof SyntaxError ? usage : error.message) + '\n',
    );
    process.exitCode = 1;
  });
}
