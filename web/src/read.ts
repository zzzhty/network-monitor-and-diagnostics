import { mount } from 'svelte';
import { writable } from 'svelte/store';
import type { Sample, Incident, Gap } from './api';
import Paths from './Paths.svelte';
import Gaps from './Gaps.svelte';
import Probes from './Probes.svelte';
import Incidents from './Incidents.svelte';
export { capabilities, snapshot, postJSON } from './api';
export { installTheme } from './theme';

interface View {
  samples: Sample[];
  incidents: Incident[];
  gaps: Gap[];
  fresh: boolean;
  recent: (sample: Sample) => boolean;
}

export function mountViews() {
  const view = writable<View>({samples: [], incidents: [], gaps: [], fresh: false, recent: () => false});
  const props = { view };
  mount(Paths, {target: document.getElementById('paths')!, props});
  mount(Gaps, {target: document.getElementById('gaps')!, props});
  mount(Probes, {target: document.getElementById('probe-list')!, props});
  mount(Incidents, {target: document.getElementById('incident-list')!, props});
  return view.set;
}
export type { View };
export { overview } from './overview';
export { finite, date } from './format';
