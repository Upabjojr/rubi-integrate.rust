"""Export the Rubi test suite (`../rubi-integration-test-suite`, SymPy objects
in Python modules) to JSON Lines that the Rust scorecard reads.

    python tools/export_test_suite.py [--suite DIR] [--out FILE]

This only converts data: each case's integrand, variable and expected
antiderivative are printed in SymPy syntax (which sympy-extras-core's parser
reads). No mathematics is done here.
"""
import argparse
import importlib.util
import json
import sys
from pathlib import Path


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--suite', default='../rubi-integration-test-suite')
    ap.add_argument('--out', default='target/test-suite/cases.jsonl')
    args = ap.parse_args()
    suite = Path(args.suite).resolve()
    sys.path.insert(0, str(suite))
    package = suite / 'rubi_integration_test_suite'
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    n = 0
    with out.open('w', encoding='utf-8') as fh:
        for path in sorted(package.rglob('t_*.py')):
            rel = path.relative_to(package).with_suffix('').as_posix()
            spec = importlib.util.spec_from_file_location('suite_' + rel.replace('/', '_'), path)
            mod = importlib.util.module_from_spec(spec)
            try:
                spec.loader.exec_module(mod)
            except Exception as e:  # a module that does not load is reported, not fatal
                print(f'{rel}: {type(e).__name__}: {e}', file=sys.stderr)
                continue
            for i, case in enumerate(getattr(mod, 'TEST_CASES', [])):
                fh.write(json.dumps({
                    'module': rel,
                    'source': getattr(mod, 'SOURCE_FILE', ''),
                    'index': i,
                    'integrand': str(case.integrand),
                    'variable': str(case.variable),
                    'integral': str(case.integral),
                    'steps': case.num_steps,
                }) + '\n')
                n += 1
            print(f'{rel}: {len(getattr(mod, "TEST_CASES", []))}', file=sys.stderr)
    print(f'{n} cases -> {out}', file=sys.stderr)


if __name__ == '__main__':
    main()
