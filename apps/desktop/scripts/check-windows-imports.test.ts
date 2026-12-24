import { describe, expect, it } from 'bun:test';

const SCRIPT = `${import.meta.dir}/check-windows-imports.py`;

function missingImports(imports: string[], bundled: string[]): string[] {
  const program = [
    'import importlib.util, json, sys',
    `spec = importlib.util.spec_from_file_location('check', ${JSON.stringify(SCRIPT)})`,
    'module = importlib.util.module_from_spec(spec)',
    'spec.loader.exec_module(module)',
    'imports, bundled = json.loads(sys.argv[1])',
    'print(json.dumps(module.missing_imports(imports, set(bundled))))',
  ].join('\n');
  const result = Bun.spawnSync([
    'python3',
    '-I',
    '-B',
    '-c',
    program,
    JSON.stringify([imports, bundled]),
  ]);
  return JSON.parse(result.stdout.toString());
}

describe('windows import check', () => {
  it('treats the Vulkan loader as a system DLL that comes with the graphics driver', () => {
    expect(missingImports(['vulkan-1.dll', 'KERNEL32.dll'], [])).toEqual([]);
  });

  it('still reports a DLL that is neither shipped nor a system DLL', () => {
    expect(missingImports(['ggml.dll', 'cudart64_12.dll'], ['ggml.dll'])).toEqual([
      'cudart64_12.dll',
    ]);
  });
});
