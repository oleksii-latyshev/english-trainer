#!/usr/bin/env python3
"""Fails when a bundled Windows exe or DLL imports a DLL that is neither shipped next to it nor a Windows system DLL."""
import argparse
import re
import subprocess
import sys
from pathlib import Path

SYSTEM_DLLS = {
    'advapi32.dll', 'bcrypt.dll', 'cfgmgr32.dll', 'combase.dll', 'comctl32.dll', 'comdlg32.dll',
    'crypt32.dll', 'd3d11.dll', 'd3d12.dll', 'dbghelp.dll', 'dwmapi.dll', 'dxgi.dll', 'gdi32.dll',
    'imm32.dll', 'iphlpapi.dll', 'kernel32.dll', 'mf.dll', 'mfplat.dll', 'mfreadwrite.dll',
    'mmdevapi.dll', 'msvcrt.dll', 'ntdll.dll', 'ole32.dll', 'oleaut32.dll', 'powrprof.dll',
    'psapi.dll', 'rpcrt4.dll', 'secur32.dll', 'setupapi.dll', 'shell32.dll', 'shlwapi.dll',
    'ucrtbase.dll', 'user32.dll', 'userenv.dll', 'version.dll', 'winmm.dll', 'ws2_32.dll',
    'nvcuda.dll', 'nvml.dll',
}
SYSTEM_PREFIXES = ('api-ms-win-', 'ext-ms-win-')
SECTION = re.compile(r'following (?:delay load )?dependencies:', re.IGNORECASE)
NAME = re.compile(r'^\s+(\S+\.dll)\s*$', re.IGNORECASE)


def parse_dependents(output):
    names = []
    in_section = False
    for line in output.splitlines():
        if SECTION.search(line):
            in_section = True
        elif in_section and (match := NAME.match(line)):
            names.append(match.group(1))
        elif in_section and line.strip():
            in_section = False
    return names


def is_system(name):
    lowered = name.lower()
    return lowered in SYSTEM_DLLS or lowered.startswith(SYSTEM_PREFIXES)


def missing_imports(imports, bundled):
    return sorted({name for name in imports if name.lower() not in bundled and not is_system(name)})


def dependents(binary):
    result = subprocess.run(
        ['dumpbin', '/nologo', '/dependents', str(binary)], capture_output=True, text=True, check=True
    )
    return parse_dependents(result.stdout)


def check_directory(directory):
    bundled = {path.name.lower() for path in directory.iterdir() if path.is_file()}
    failures = []
    for binary in sorted(p for p in directory.iterdir() if p.suffix.lower() in ('.exe', '.dll')):
        imports = dependents(binary)
        print(f'{binary.name}: {", ".join(imports) or "no imports"}')
        failures.extend(f'{binary.name} needs {name}' for name in missing_imports(imports, bundled))
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directories', nargs='+', type=Path)
    args = parser.parse_args()
    failures = []
    for directory in args.directories:
        print(f'== {directory}')
        failures.extend(f'{directory}: {failure}' for failure in check_directory(directory))
    if failures:
        print('Imports that are neither bundled nor Windows system DLLs:', file=sys.stderr)
        print('\n'.join(failures), file=sys.stderr)
        sys.exit(1)


if __name__ == '__main__':
    main()
