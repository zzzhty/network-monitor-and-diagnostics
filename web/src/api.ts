type Row = Record<string, unknown>;
export interface Sample extends Row {
  id: string;
  type?: string;
  path?: string;
  status?: string;
  observed_at?: number;
  timings?: Record<string, number>;
}
export interface Incident extends Row {
  first_failure?: number;
  recovered_at?: number;
  end_reason?: string;
}
export interface Gap extends Row {
  start?: number;
  end?: number;
  reason?: string;
}
export interface Snapshot {
  schema_version: 1;
  collector: Row;
  samples: Sample[];
  incidents: Incident[];
  gaps: Gap[];
}
interface Capabilities extends Row {
  schema_version: 1;
  native_desktop?: boolean;
  platform?: string;
  local_egress_control?: boolean;
  channel_management?: boolean;
  config_management?: boolean;
  network_mutations?: boolean;
  daemon?: boolean;
}
const object = (v: unknown): v is Row => !!v && typeof v === 'object' && !Array.isArray(v);
const rows = (v: unknown): v is Row[] => Array.isArray(v) && v.every(object);

export async function capabilities(response: Response): Promise<Capabilities | null> {
  if (!response.ok) return null;
  const data: unknown = await response.json();
  if (!object(data) || data.schema_version !== 1) return null;
  if (['native_desktop', 'local_egress_control', 'channel_management', 'config_management',
    'network_mutations', 'daemon'].some(key => key in data && typeof data[key] !== 'boolean')) return null;
  return data as Capabilities;
}

export async function snapshot(response: Response): Promise<Snapshot> {
  if (!response.ok) throw new Error('snapshot_http_error');
  const data: unknown = await response.json();
  if (!object(data) || data.schema_version !== 1 || !object(data.collector)
    || !rows(data.samples) || !rows(data.incidents) || !rows(data.gaps)
    || data.samples.some(s => typeof s.id !== 'string')) throw new Error('invalid_snapshot');
  return { ...data, schema_version: 1, collector: data.collector,
    samples: data.samples as Sample[], incidents: data.incidents, gaps: data.gaps };
}

export async function postJSON(path: string, body: Row, timeoutMs: number, allowed: () => boolean) {
  if (!allowed()) throw new Error('read_only');
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), timeoutMs);
  try {
    const response = await fetch(path, {
      method: 'POST', signal: controller.signal, cache: 'no-store', credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json' }, body: JSON.stringify(body)
    });
    const data: unknown = await response.json().catch(() => null);
    if (!response.ok) {
      throw new Error(object(data) && typeof data.error === 'string' ? data.error : 'http_' + response.status);
    }
    if (!object(data)) throw new Error('invalid_response');
    return data;
  } finally {
    clearTimeout(timeout);
  }
}
