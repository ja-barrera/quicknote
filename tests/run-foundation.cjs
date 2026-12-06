const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const cp = require('node:child_process');
const root = path.resolve(__dirname, '..');
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'quicknote-tests-'));
try {
  const tsc = require.resolve('typescript/bin/tsc', { paths: [root] });
  const source = path.join(tmp, 'src');
  const output = path.join(tmp, 'out');
  fs.mkdirSync(source);
  for (const file of ['imageQueue.ts', 'captureDraft.ts']) {
    fs.copyFileSync(path.join(root, 'src', file), path.join(source, file));
  }
  // Isolate the test compilation from the application's tsconfig and ESM package.
  fs.writeFileSync(path.join(tmp, 'package.json'), JSON.stringify({ type: 'commonjs' }));
  const config = path.join(tmp, 'tsconfig.json');
  fs.writeFileSync(config, JSON.stringify({
    compilerOptions: {
      target: 'ES2022', module: 'Node16', moduleResolution: 'Node16',
      strict: true, skipLibCheck: true, types: [], rootDir: './src', outDir: './out',
      noEmitOnError: true
    },
    files: ['./src/imageQueue.ts', './src/captureDraft.ts']
  }));
  cp.execFileSync(process.execPath, [tsc, '--project', config], { stdio: 'inherit', cwd: tmp });
  const imageQueue = path.join(output, 'imageQueue.js');
  const captureDraft = path.join(output, 'captureDraft.js');
  for (const file of ['imageQueue.test.cjs', 'imageQueue.regression.test.cjs']) {
    cp.execFileSync(process.execPath, [path.join(__dirname, file), imageQueue], { stdio: 'inherit' });
  }
  cp.execFileSync(process.execPath, [path.join(__dirname, 'captureDraft.test.cjs'), captureDraft, imageQueue], { stdio: 'inherit' });
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
