const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const cp = require('node:child_process');
const root = path.resolve(__dirname, '..');
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'quicknote-tests-'));
try {
  const tsc = require.resolve('typescript/bin/tsc', { paths: [root] });
  const config = path.join(tmp, 'tsconfig.json');
  const output = path.join(tmp, 'out');
  fs.writeFileSync(config, JSON.stringify({
    compilerOptions: {
      target: 'ES2022',
      module: 'CommonJS',
      strict: true,
      skipLibCheck: true,
      noEmitOnError: true,
      types: [],
      rootDir: path.join(root, 'src'),
      outDir: output,
    },
    files: [path.join(root, 'src', 'imageQueue.ts')],
  }, null, 2));
  fs.writeFileSync(path.join(tmp, 'package.json'), JSON.stringify({ type: 'commonjs' }));
  cp.execFileSync(process.execPath, [tsc, '--project', config], { stdio: 'inherit', cwd: tmp });
  const compiled = path.join(output, 'imageQueue.js');
  for (const file of ['imageQueue.test.cjs', 'imageQueue.regression.test.cjs']) {
    cp.execFileSync(process.execPath, [path.join(__dirname, file), compiled], { stdio: 'inherit', cwd: root });
  }
} finally {
  fs.rmSync(tmp, { recursive: true, force: true });
}
