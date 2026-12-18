import type { FomodConfig, FomodFileEntry, FomodGroup, FomodStep } from './types';
import { computeActiveFlags, evaluateConditionalPatterns, isStepVisible } from './flags';
import { getState } from '../../../state';

export interface FomodState {
  config: FomodConfig | null;
  zipPath: string;
  customName?: string;
  version?: string;
  existingMod?: any;
  currentStepIndex: number;
  openAccordionGroup: string | null;
  selections: Map<string, Set<string>>; // groupKey -> Set of plugin.name
  flags: Map<string, string>;
  rememberedSelections: Set<string>; // "${groupKey}::${plugin.name}"
  groupKeyMap: WeakMap<FomodGroup, string>;
}

const state: FomodState = {
  config: null,
  zipPath: '',
  currentStepIndex: 0,
  openAccordionGroup: null,
  selections: new Map(),
  flags: new Map(),
  rememberedSelections: new Set(),
  groupKeyMap: new WeakMap(),
};

export function getFomodState(): FomodState {
  return state;
}

export function getGroupKey(group: FomodGroup): string {
  return state.groupKeyMap.get(group) || group.name;
}

export function initFomodState(
  config: FomodConfig,
  zipPath: string,
  existingMod?: any,
  options?: { customName?: string; version?: string }
): void {
  state.config = config;
  state.zipPath = zipPath;
  state.existingMod = existingMod;
  state.customName = options?.customName;
  state.version = options?.version;
  state.currentStepIndex = 0;
  state.openAccordionGroup = null;
  state.selections = new Map();
  state.flags = new Map();
  state.rememberedSelections = new Set();
  state.groupKeyMap = new WeakMap();

  let savedChoices: Record<string, string[]> | undefined | null = existingMod?.fomodChoices;
  if (!savedChoices && existingMod) {
    try {
      const allMods = getState()?.allMods;
      const found = allMods?.find(
        (m) => (existingMod.id && m.id === existingMod.id) || (existingMod.name && m.name === existingMod.name)
      );
      if (found?.fomodChoices) {
        savedChoices = found.fomodChoices;
      }
    } catch {
      // ignore
    }
  }

  // Assign unique step-scoped keys so identical group names across steps never overwrite each other
  const usedKeys = new Set<string>();
  for (const step of config.installSteps || []) {
    for (const group of step.groups || []) {
      const baseKey = `${step.name}::${group.name}`;
      let groupKey = baseKey;
      let suffix = 2;
      while (usedKeys.has(groupKey)) {
        groupKey = `${baseKey}#${suffix}`;
        suffix++;
      }
      usedKeys.add(groupKey);
      state.groupKeyMap.set(group, groupKey);

      const selectedSet = new Set<string>();
      const savedGroupPlugins = savedChoices
        ? (savedChoices[groupKey]?.length ? savedChoices[groupKey] : savedChoices[group.name])
        : undefined;

      if (savedGroupPlugins && savedGroupPlugins.length > 0) {
        let validSaved = savedGroupPlugins.filter((savedName) =>
          group.plugins.some((p) => p.name === savedName && p.typeDescriptor !== 'NotUsable')
        );

        if (group.groupType === 'SelectExactlyOne' || group.groupType === 'SelectAtMostOne') {
          if (validSaved.length > 1) {
            validSaved = [validSaved[0]];
          }
        }

        if (validSaved.length > 0) {
          for (const pluginName of validSaved) {
            selectedSet.add(pluginName);
            state.rememberedSelections.add(`${groupKey}::${pluginName}`);
          }
        }
      }

      // If no valid saved selections were found or applied for this group, fallback to defaults
      if (selectedSet.size === 0) {
        if (group.groupType === 'SelectAll') {
          for (const p of group.plugins) {
            if (p.typeDescriptor !== 'NotUsable') {
              selectedSet.add(p.name);
            }
          }
        } else if (group.groupType === 'SelectExactlyOne') {
          const preferred =
            group.plugins.find((p) => p.typeDescriptor === 'Required') ||
            group.plugins.find((p) => p.typeDescriptor === 'Recommended') ||
            group.plugins.find((p) => p.name.toLowerCase().includes('(recommended)')) ||
            group.plugins.find((p) => p.typeDescriptor !== 'NotUsable');

          if (preferred) {
            selectedSet.add(preferred.name);
          }
        } else {
          // SelectAny, SelectAtLeastOne, SelectAtMostOne
          for (const p of group.plugins) {
            if (p.typeDescriptor === 'NotUsable') continue;
            if (
              p.typeDescriptor === 'Required' ||
              p.typeDescriptor === 'Recommended' ||
              p.name.toLowerCase().includes('(recommended)')
            ) {
              selectedSet.add(p.name);
              if (group.groupType === 'SelectAtMostOne') {
                break;
              }
            }
          }
        }
      }

      state.selections.set(groupKey, selectedSet);
    }
  }

  // Initial flag evaluation
  state.flags = computeActiveFlags(config, state.selections, getGroupKey);
}

export function getVisibleSteps(): FomodStep[] {
  if (!state.config) return [];
  return (state.config.installSteps || []).filter((step) => isStepVisible(step, state.flags));
}

export function getCurrentVisibleStep(): FomodStep | null {
  const visible = getVisibleSteps();
  if (state.currentStepIndex < 0 || state.currentStepIndex >= visible.length) {
    return null;
  }
  return visible[state.currentStepIndex];
}

export function setPluginSelection(
  group: FomodGroup,
  pluginName: string,
  isSelected: boolean
): void {
  const groupKey = getGroupKey(group);
  let groupSet = state.selections.get(groupKey);
  if (!groupSet) {
    groupSet = new Set();
    state.selections.set(groupKey, groupSet);
  }

  if (group.groupType === 'SelectExactlyOne') {
    groupSet.clear();
    if (isSelected) {
      groupSet.add(pluginName);
    }
  } else if (group.groupType === 'SelectAtMostOne') {
    if (isSelected) {
      groupSet.clear();
      groupSet.add(pluginName);
    } else {
      groupSet.delete(pluginName);
    }
  } else {
    // SelectAny, SelectAtLeastOne, SelectAll
    if (isSelected) {
      groupSet.add(pluginName);
    } else {
      groupSet.delete(pluginName);
    }
  }

  if (state.config) {
    state.flags = computeActiveFlags(state.config, state.selections, getGroupKey);
  }
}

export function isGroupValid(group: FomodGroup): boolean {
  const groupSet = state.selections.get(getGroupKey(group));
  const count = groupSet ? groupSet.size : 0;

  switch (group.groupType) {
    case 'SelectExactlyOne':
      return count === 1;
    case 'SelectAtLeastOne':
      return count >= 1;
    case 'SelectAtMostOne':
      return count <= 1;
    case 'SelectAll':
      return count === group.plugins.filter((p) => p.typeDescriptor !== 'NotUsable').length;
    case 'SelectAny':
    default:
      return true;
  }
}

export function isStepValid(step: FomodStep | null | undefined): boolean {
  if (!step) return true;
  for (const group of step.groups || []) {
    if (!isGroupValid(group)) {
      return false;
    }
  }
  return true;
}

export function isCurrentStepValid(): boolean {
  return isStepValid(getCurrentVisibleStep());
}

export function collectAllSelectedFiles(): FomodFileEntry[] {
  if (!state.config) return [];

  const files: FomodFileEntry[] = [];

  // 1. Module required files
  if (state.config.requiredInstallFiles) {
    files.push(...state.config.requiredInstallFiles);
  }

  // 2. Visible steps selected plugins files
  const visibleSteps = getVisibleSteps();
  for (const step of visibleSteps) {
    for (const group of step.groups) {
      const selectedNames = state.selections.get(getGroupKey(group));
      if (!selectedNames) continue;

      for (const plugin of group.plugins) {
        if (selectedNames.has(plugin.name) && plugin.files) {
          files.push(...plugin.files);
        }
      }
    }
  }

  // 3. Conditional pattern files
  if (state.config.conditionalFileInstalls) {
    const conditionalFiles = evaluateConditionalPatterns(
      state.config.conditionalFileInstalls,
      state.flags
    );
    files.push(...conditionalFiles);
  }

  return files;
}
