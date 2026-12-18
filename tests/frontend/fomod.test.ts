import { describe, it, expect, vi } from 'vitest';

vi.hoisted(() => {
  if (typeof globalThis.localStorage === 'undefined') {
    const store = new Map<string, string>();
    (globalThis as Record<string, unknown>).localStorage = {
      getItem: (key: string) => store.get(key) ?? null,
      setItem: (key: string, value: string) => {
        store.set(key, String(value));
      },
      removeItem: (key: string) => {
        store.delete(key);
      },
      clear: () => {
        store.clear();
      },
    };
  }
});

import type { FomodConfig, FomodGroup, FomodPlugin } from '../../src/ui/modals/fomod/types';
import {
  isVisibilitySatisfied,
  isStepVisible,
  computeActiveFlags,
  evaluateConditionalPatterns,
} from '../../src/ui/modals/fomod/flags';
import {
  initFomodState,
  getFomodState,
  getGroupKey,
} from '../../src/ui/modals/fomod/state';
import {
  normalizeVersionToken,
  isValidVersionCandidate,
  resolveFomodVersionConsensus,
} from '../../src/ui/modals/fomod/version';

function makePlugin(
  name: string,
  typeDescriptor: FomodPlugin['typeDescriptor'] = 'Optional',
  conditionFlags: FomodPlugin['conditionFlags'] = []
): FomodPlugin {
  return {
    id: name.toLowerCase(),
    name,
    description: '',
    typeDescriptor,
    files: [{ source: `${name}.pak`, destination: `~mods/${name}.pak`, priority: 0 }],
    conditionFlags,
  };
}

function makeConfig(installSteps: FomodConfig['installSteps']): FomodConfig {
  return {
    moduleName: 'TestMod',
    requiredInstallFiles: [],
    installSteps,
    conditionalFileInstalls: [],
  };
}

describe('FOMOD flags & visibility evaluator', () => {
  it('handles empty, And, and Or visibility conditions', () => {
    const flags = new Map<string, string>([
      ['mode', 'hard'],
      ['extra', 'on'],
    ]);

    expect(isVisibilitySatisfied(undefined, flags)).toBe(true);
    expect(isVisibilitySatisfied({ operator: 'And', flagDependencies: [] }, flags)).toBe(true);
    expect(
      isVisibilitySatisfied(
        {
          operator: 'And',
          flagDependencies: [
            { flag: 'mode', value: 'hard' },
            { flag: 'extra', value: 'on' },
          ],
        },
        flags
      )
    ).toBe(true);
    expect(
      isVisibilitySatisfied(
        {
          operator: 'And',
          flagDependencies: [
            { flag: 'mode', value: 'hard' },
            { flag: 'extra', value: 'off' },
          ],
        },
        flags
      )
    ).toBe(false);
    expect(
      isVisibilitySatisfied(
        {
          operator: 'Or',
          flagDependencies: [
            { flag: 'mode', value: 'easy' },
            { flag: 'extra', value: 'on' },
          ],
        },
        flags
      )
    ).toBe(true);
  });

  it('computes active flags using step-scoped group keys and evaluates conditional patterns', () => {
    const groupA: FomodGroup = {
      name: 'Variant',
      groupType: 'SelectExactlyOne',
      plugins: [makePlugin('Dark', 'Recommended', [{ name: 'theme', value: 'dark' }])],
    };
    const config = makeConfig([
      { name: 'Step 1', groups: [groupA] },
      {
        name: 'Step 2',
        visible: { operator: 'And', flagDependencies: [{ flag: 'theme', value: 'dark' }] },
        groups: [],
      },
    ]);

    const selections = new Map<string, Set<string>>([['Step 1::Variant', new Set(['Dark'])]]);
    const flags = computeActiveFlags(config, selections, (g) =>
      g === groupA ? 'Step 1::Variant' : g.name
    );

    expect(flags.get('theme')).toBe('dark');
    expect(isStepVisible(config.installSteps[1], flags)).toBe(true);

    const matched = evaluateConditionalPatterns(
      [
        {
          dependencies: { operator: 'And', flagDependencies: [{ flag: 'theme', value: 'dark' }] },
          files: [{ source: 'dark.pak', destination: '~mods/dark.pak', priority: 1 }],
        },
        {
          dependencies: { operator: 'And', flagDependencies: [{ flag: 'theme', value: 'light' }] },
          files: [{ source: 'light.pak', destination: '~mods/light.pak', priority: 1 }],
        },
      ],
      flags
    );
    expect(matched).toHaveLength(1);
    expect(matched[0].source).toBe('dark.pak');
  });
});

describe('FOMOD state initialization & regression guards', () => {
  it('scopes identical group names per step so Recommended selections do not collide', () => {
    const groupStep1: FomodGroup = {
      name: 'Options',
      groupType: 'SelectExactlyOne',
      plugins: [makePlugin('Alpha', 'Recommended'), makePlugin('Beta', 'Optional')],
    };
    const groupStep2: FomodGroup = {
      name: 'Options',
      groupType: 'SelectExactlyOne',
      plugins: [makePlugin('Gamma', 'Optional'), makePlugin('Delta', 'Recommended')],
    };

    const config = makeConfig([
      { name: 'Step 1', groups: [groupStep1] },
      { name: 'Step 2', groups: [groupStep2] },
    ]);

    initFomodState(config, 'test.zip');
    const st = getFomodState();

    const key1 = getGroupKey(groupStep1);
    const key2 = getGroupKey(groupStep2);
    expect(key1).toBe('Step 1::Options');
    expect(key2).toBe('Step 2::Options');
    expect(Array.from(st.selections.get(key1) ?? [])).toEqual(['Alpha']);
    expect(Array.from(st.selections.get(key2) ?? [])).toEqual(['Delta']);
  });

  it('caps SelectAtMostOne default pre-selection at 1 and skips NotUsable', () => {
    const optionalGroup: FomodGroup = {
      name: 'Base Size',
      groupType: 'SelectAtMostOne',
      plugins: [
        makePlugin('Blocked', 'NotUsable'),
        makePlugin('Small', 'Recommended'),
        makePlugin('Large', 'Recommended'),
      ],
    };

    initFomodState(makeConfig([{ name: 'Step 1', groups: [optionalGroup] }]), 'test.zip');
    const selected = Array.from(getFomodState().selections.get('Step 1::Base Size') ?? []);
    expect(selected).toEqual(['Small']);
  });

  it('restores legacy bare group-name fomodChoices while skipping NotUsable entries', () => {
    const group: FomodGroup = {
      name: 'Presets',
      groupType: 'SelectAtMostOne',
      plugins: [makePlugin('Old', 'NotUsable'), makePlugin('Balanced', 'Optional')],
    };

    initFomodState(makeConfig([{ name: 'Main', groups: [group] }]), 'test.zip', {
      fomodChoices: { Presets: ['Old', 'Balanced'] },
    });
    const selected = Array.from(getFomodState().selections.get('Main::Presets') ?? []);
    expect(selected).toEqual(['Balanced']);
  });
});

describe('FOMOD version consensus resolver', () => {
  it('normalizes tokens and filters invalid candidates', () => {
    expect(normalizeVersionToken(' v1.2.3 ')).toBe('1.2.3');
    expect(isValidVersionCandidate('unknown')).toBe(false);
    expect(isValidVersionCandidate('1.0.0')).toBe(true);
  });

  it('picks majority consensus or highest version on disagreement', () => {
    expect(resolveFomodVersionConsensus('1.2.0', '9.9.9', 'v1.2.0')).toBe('1.2.0');
    expect(resolveFomodVersionConsensus('1.2.0', 'v1.2.0', null)).toBe('1.2.0');
    expect(resolveFomodVersionConsensus('1.0.0', '1.4.2', '1.2.0')).toBe('1.4.2');
    expect(resolveFomodVersionConsensus('unknown', null, undefined, '1.0.0')).toBe('1.0.0');
  });
});
