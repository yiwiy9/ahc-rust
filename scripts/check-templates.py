#!/usr/bin/env python3
"""Generate, paste, compile and score the actual single-file examples offline."""
from pathlib import Path
import json
import re
import shutil
import subprocess

from verification import ROOT, example_workspace


def build_and_generate(contest, environment, cases=2):
    # Share solver dependencies, but isolate each contest's gen and vis binaries.
    subprocess.run(['cargo', 'build', '--offline', '--release', '--bins'],
                   cwd=contest, env=environment, check=True)
    tools = contest / 'tools/target'
    subprocess.run(['cargo', 'build', '--offline', '--release', '--manifest-path', 'tools/Cargo.toml'],
                   cwd=contest, env=dict(environment, CARGO_TARGET_DIR=str(tools)), check=True)
    seeds = contest / 'seeds.txt'
    seeds.write_text(''.join(f'{seed}\n' for seed in range(cases)))
    subprocess.run([tools / 'release/gen', seeds], cwd=contest, env=environment, check=True)
    return Path(environment['CARGO_TARGET_DIR']) / 'release'


def check_practice(problem, width, cases=2):
    contest, environment = example_workspace('practice-check-', problem)
    source = contest / 'src/bin/a.rs'
    original = source.read_bytes()
    assert b'impl ConstructiveState for State' in original and b'include!(' not in original
    assert b'// AHC_SINGLE_FILE_TEMPLATE_V1' in original
    lite = contest / 'src/bin/lite.rs'
    shutil.copyfile(ROOT / f'examples/lite/{problem}.rs', lite)
    assert f'/contests/{problem}/tasks/{problem}_a' in (contest / 'ahc.toml').read_text()
    # The same tools must also work as a rehearsal without revealing the sample solution.
    subprocess.run(['./scripts/new.sh', 'rehearsal', f'--example={problem}', '--lite'],
                   cwd=contest.parents[1], env=environment, check=True)
    rehearsal = contest.parent / 'rehearsal'
    starter = (rehearsal / 'src/bin/a.rs').read_bytes()
    assert starter != original and b'fn solve(input: &Input) -> Output' in starter
    assert b'type State' not in starter and b'type Action' not in starter
    assert b'let answer = greedy(' in (rehearsal / 'samples/lite.rs').read_bytes()
    assert (rehearsal / 'tools/src/lib.rs').read_bytes() == (contest / 'tools/src/lib.rs').read_bytes()
    assert f'/contests/{problem}/tasks/{problem}_a' in (rehearsal / 'ahc.toml').read_text()
    for size, extra in [(1, ['--out', 'width1']), (width, []), (width, ['--edge'])]:
        subprocess.run(['./scripts/beam.sh', 'a', str(size), *extra],
                       cwd=contest, env=environment, check=True)
    for name, flags in [('lite_width1', []), ('lite_beam', []), ('lite_edge', ['--edge'])]:
        size = 1 if name == 'lite_width1' else width
        subprocess.run(['./scripts/beam.sh', 'lite', str(size), '--out', name, *flags],
                       cwd=contest, env=environment, check=True)
    target = build_and_generate(contest, environment, cases)
    scores = {'a': [], 'beam': []}
    for seed in range(cases):
        path = contest / f'in/{seed:04}.txt'
        data = path.read_bytes()
        outputs = {name: subprocess.check_output([target / name], cwd=contest, env=environment, input=data)
                   for name in ('a', 'width1', 'beam', 'edge', 'lite', 'lite_width1', 'lite_beam', 'lite_edge')}
        assert outputs['a'] == outputs['width1'] == outputs['lite'] == outputs['lite_width1'], (problem, seed, 'width 1')
        assert outputs['beam'] == outputs['edge'] == outputs['lite_beam'] == outputs['lite_edge'], (problem, seed, 'edge')
        for name, values in scores.items():
            out = contest / f'{name}-{seed}.txt'
            out.write_bytes(outputs[name])
            result = subprocess.check_output([contest / 'tools/target/release/vis', '--no-vis', path, out],
                                             cwd=contest, env=environment, text=True)
            # These tools also exit successfully for illegal answers, with an extra diagnostic.
            match = re.fullmatch(r'Score = (\d+)', result.strip())
            assert match and int(match[1]) > (150 if problem == 'ahc073' else 0), (problem, seed, name, result)
            values.append(int(match[1]))
    assert source.read_bytes() == original
    assert lite.read_bytes() == (ROOT / f'examples/lite/{problem}.rs').read_bytes()
    (contest / 'verification-scores.json').write_text(json.dumps(scores, indent=2))
    print(f'Practice verification passed: {contest}')


def main():
    destination, environment = example_workspace('template-check-')
    source = destination / 'src/bin/a.rs'
    initial = source.read_text()
    assert 'include!(' not in initial
    assert 'proconio::input' in initial and 'pub raw: String' not in initial
    assert list((destination / 'src').rglob('*.rs')) == [source]

    def run(*args, **kwargs):
        return subprocess.run(args, cwd=destination, env=environment, check=True, **kwargs)

    # Copying a file under src/bin must work without registering a Cargo target.
    shutil.copyfile(source, destination / 'src/bin/manual_copy.rs')
    full = destination / 'src/bin/full.rs'
    shutil.copyfile(destination / 'samples/complete/greedy.rs', full)
    # Removing the optional preview must leave a working clone-and-advance fallback.
    fallback, removed = re.subn(
        r'(?m)^        fn evaluated_value_after\(&self, input: &Input, action: &Action\) -> i64 \{\n'
        r'            self\.value \+ self\.gain\(input, action\)\n        \}\n',
        '', full.read_text(),
    )
    assert removed == 1
    (destination / 'src/bin/fallback_copy.rs').write_text(fallback)
    solvers = ['beam', 'beam_fast', 'random_search', 'local_search_direct', 'local_search_rebuild']
    for name in solvers:
        shutil.copyfile(destination / f'samples/complete/{name}.rs', destination / f'src/bin/{name}.rs')
        # Also test the user's intended workflow: keep their State, paste only the addition.
        pasted = initial
        if name.startswith('local_search'):
            pasted = pasted.replace('fn main() {', 'fn main() {\n    let started_at = std::time::Instant::now();')
            pasted = pasted.replace('let output = state.into_output();',
                                    f'let output = state.into_output();\n    let output = {name}::improve(&input, output, started_at);')
        else:
            call = {
                'beam': 'beam::solve_beam(&input, State::new(&input), 100)',
                'beam_fast': 'beam_fast::solve_beam_fast(&input, State::new(&input), 100)',
                'random_search': 'random_search::solve_seeded(&input, &State::new(&input), 20, 3, 42)',
            }[name]
            original = 'let state = solve_greedy(&input, State::new(&input));'
            assert pasted.count(original) == 1
            pasted = pasted.replace(original, f'let state = {call};')
        pasted += '\n' + (destination / f'samples/{name}.rs').read_text()
        assert 'include!(' not in pasted
        (destination / f'src/bin/pasted_{name}.rs').write_text(pasted)

    # The first loop and its split version must make the same decisions.
    subprocess.run(['./scripts/new.sh', 'starter', '--example', '--lite'],
                   cwd=destination.parents[1], env=environment, check=True)
    starter = destination.parent / 'starter'
    assert not (starter / 'samples/complete').exists()
    assert (starter / 'samples/lite.rs').read_bytes() == (destination / 'samples/lite.rs').read_bytes()
    shutil.copyfile(starter / 'src/bin/a.rs', destination / 'src/bin/lite_start.rs')
    # A script called from the workspace root must still target the specified contest.
    shutil.copyfile(starter / 'samples/lite.rs', starter / 'src/bin/split.rs')
    subprocess.run(['./contests/starter/scripts/beam.sh', 'split', '1'],
                   cwd=destination.parents[1], env=environment, check=True)
    assert (starter / 'src/bin/beam.rs').is_file()
    # Both engines must preserve the split greedy solver.
    lite = destination / 'src/bin/lite.rs'
    shutil.copyfile(destination / 'samples/lite.rs', lite)
    original_lite = lite.read_bytes()
    generated = []
    for solver, key in [('a', '&s.last_held[..3]'), ('lite', '&s[..3]')]:
        for mode in ('normal', 'edge'):
            for width in (1, 100):
                name = f'{solver}_{mode}_{width}'
                generated.append(name)
                origin = 'full' if (solver, mode) == ('a', 'edge') else solver
                run('./scripts/beam.sh', origin, str(width), '--out', name,
                    *(['--edge'] if mode == 'edge' else []))
                source_text = (destination / f'src/bin/{name}.rs').read_text()
                assert 'include!(' not in source_text
                # Activate the same partial Zobrist key on both kinds of State.
                if width == 100:
                    for old, new in [
                        ('const DEDUP: bool = false;', 'const DEDUP: bool = true;'),
                        ('const MAX_PER_HASH: usize = 1;', 'const MAX_PER_HASH: usize = 2;'),
                        ('const STATE_HASH: Option<fn(&State) -> u64> = None;',
                         f'const STATE_HASH: Option<fn(&State) -> u64> = Some(|s| zobrist::hash({key}));'),
                    ]:
                        assert source_text.count(old) == 1
                        source_text = source_text.replace(old, new)
                    dedup = f'{solver}_{mode}_dedup'
                    generated.append(dedup)
                    (destination / f'src/bin/{dedup}.rs').write_text(source_text)
    assert lite.read_bytes() == original_lite

    tests = destination / 'tests'
    tests.mkdir()
    for name in ['engines.rs', 'intro_samples.rs']:
        shutil.copyfile(ROOT / 'tests' / name, tests / name)
    shutil.copytree(ROOT / 'templates/framework', tests / 'framework')
    shutil.copyfile(ROOT / 'templates/contest/src/framework/constructive.rs', tests / 'framework/constructive.rs')
    fragments = tests / 'fragments'
    fragments.mkdir()
    shutil.copyfile(full, fragments / 'greedy.rs')
    for name in ['local_search_direct.rs', 'local_search_rebuild.rs']:
        shutil.copyfile(ROOT / 'templates/states' / name, fragments / name)
    run('cargo', 'test', '--offline', '--all-targets')
    run('cargo', 'test', '--offline', '--release', '--test', 'engines', '--test', 'intro_samples')

    # Build once, then score every complete / manually pasted binary with official tools.
    target = build_and_generate(destination, environment)
    environment['AHC_ITERATIONS'] = '20'
    names = ['a', 'full', 'manual_copy', 'fallback_copy', *solvers, *(f'pasted_{name}' for name in solvers)]
    names += ['lite_start', 'lite', *generated]
    results = {}
    for name in names:
        scores = []
        for seed in range(2):
            input_path = destination / f'in/{seed:04}.txt'
            output = run(str(target / name), input=input_path.read_text(), text=True, capture_output=True)
            lines = output.stdout.split()
            assert len(lines) == 365 and all(1 <= int(value) <= 26 for value in lines), name
            output_path = destination / f'{name}-{seed}.txt'
            output_path.write_text(output.stdout)
            scored = run(str(destination / 'tools/target/release/vis'), str(input_path), str(output_path),
                         text=True, capture_output=True)
            assert 'Score = ' in scored.stdout, scored
            scores.append(scored.stdout.strip())
        results[name] = scores
        run(str(ROOT / 'ahc'), '--contest', str(destination), 'export', '--solver', name)
        exported = destination / 'src/bin/exported_check.rs'
        shutil.copyfile(destination / f'submit/{name}.rs', exported)
        assert exported.read_text().count('https://github.com/yiwiy9/ahc-rust/tree/main/templates') == 1
        run('cargo', 'check', '--offline', '--bin', 'exported_check')
    for name in solvers:
        assert results[name] == results[f'pasted_{name}'], name
    assert results['a'] == results['manual_copy']
    assert results['a'] == results['fallback_copy']
    # This specific partial key merges branches on the bundled inputs. Check the switch
    # is wired through, even if both beam engines would otherwise ignore it identically.
    assert any((destination / f'lite_normal_dedup-{seed}.txt').read_bytes() !=
               (destination / f'lite_normal_100-{seed}.txt').read_bytes() for seed in range(2))
    for seed in range(2):
        for group in [('a', 'full', 'a_normal_1', 'a_edge_1', 'lite_start', 'lite', 'lite_normal_1', 'lite_edge_1'),
                      ('beam', 'a_normal_100', 'a_edge_100', 'lite_normal_100', 'lite_edge_100'),
                      ('a_normal_dedup', 'a_edge_dedup', 'lite_normal_dedup', 'lite_edge_dedup')]:
            outputs = [(destination / f'{name}-{seed}.txt').read_bytes() for name in group]
            assert all(output == outputs[0] for output in outputs), (seed, group)
    assert source.read_text() == initial, 'build/run/export must not regenerate edited sources'
    (destination / 'verification-scores.json').write_text(json.dumps(results, indent=2))
    print(f'Template verification passed: {destination}')
    check_practice('ahc071', 32)
    check_practice('ahc073', 100)


if __name__ == '__main__':
    main()
