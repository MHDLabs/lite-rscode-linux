import { expect, test } from 'bun:test';
import { join } from 'node:path';

function changes(paths: string[]) {
	const run = Bun.spawnSync(['bash', join(import.meta.dir, 'ci-changes')], { stdin: Buffer.from(paths.map(path => `${path}\n`).join('')) });
	expect(run.exitCode).toBe(0);
	return Object.fromEntries(run.stdout.toString().trim().split('\n').map(line => line.split('=')));
}

test('documents, agent files and README pictures skip the Rust and deps jobs', () => {
	expect(changes(['README.md', 'AGENTS.md', 'docs/PERFORMANCE.md', '.agents/skills/gpui-test/SKILL.md', 'port/assets/icon.png'])).toEqual({
		rust: 'false',
		deps: 'false',
	});
});

test('one path outside the docs list runs Rust, while keeping deps off for portable code', () => {
	for (const path of ['native/crates/app/src/main.rs', 'port/patches/a.md', 'new-folder/file']) {
		expect(changes(['README.md', path])).toEqual({ rust: 'true', deps: 'false' });
	}
});

test('dependency and license files trigger deps checks', () => {
	for (const path of ['native/Cargo.lock', 'native/Cargo.toml', 'native/crates/app/Cargo.toml', 'native/deny.toml', 'port/tools/check-licenses']) {
		expect(changes([path]).deps).toBe('true');
	}
});


test('no path at all runs everything', () => {
	expect(changes([])).toEqual({ rust: 'true', deps: 'true' });
});
