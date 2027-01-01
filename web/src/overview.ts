import type { Sample, Snapshot } from './api';
import { date, elapsed, finite } from './format';

function shortWhen(value: number) {
  const when = new Date(value * 1000);
  const hm = when.toLocaleTimeString('zh-CN', { hour12: false, hour: '2-digit', minute: '2-digit' });
  return `${when.getMonth() + 1}/${when.getDate()} ${hm}`;
}

// Keep the static headings, notices and metric text in index.html so the
// contrast checker sees the actual elements styled in both color schemes.
export function overview(snapshot: Snapshot | null, failure: string | null, mark: (kind: string) => void) {
  const $ = (id: string) => document.getElementById(id)!;
  const text = (id: string, value: string) => { $(id).textContent = value; };
  const now = Date.now() / 1000;
  const collector = snapshot?.collector;
  const demo = collector?.data_origin === 'demo';
  const last = collector?.last_sample_at;
  const age = finite(last) ? now - last : null;
  const cycle = finite(collector?.expected_cycle_seconds) ? collector.expected_cycle_seconds
    : finite(collector?.interval_seconds) ? collector.interval_seconds : 30;
  const threshold = Math.max(30, cycle * 2);
  const fresh = !failure && collector?.state === 'fresh' && age !== null && age >= -2 && age <= threshold;
  const recent = (s: Sample) => fresh && finite(s.observed_at) && now - s.observed_at >= -2 && now - s.observed_at <= threshold;
  const stale = !failure && collector && collector.state !== 'no_data' && age !== null && age > threshold;
  $('connection').hidden = fresh;
  $('snapshot-freshness').hidden = !fresh;
  text('snapshot-freshness', fresh ? `${elapsed(Math.max(0, age!))}前 · 每 5 秒刷新` : '');
  if (!fresh) {
    const message = failure ? `${failure} 当前状态未知；旧记录仅供历史参考。`
      : collector && collector.state !== 'no_data' ? `过期或时间无效 · 当前网络未知 · 采样有效期 ${threshold} 秒`
      : '尚无监控数据。网络状态未知，请通过 nmd CLI 配置并启动采集器。';
    text('connection', message);
  }
  text('collector-state', demo ? '模拟样本' : fresh ? '最近有采样' : '未知');
  mark(demo ? 'unknown' : fresh ? 'success' : stale ? 'stale' : 'unknown');
  text('collector-detail', demo ? '未运行真实采集器' : fresh ? '进程运行状态未验证'
    : failure ? '无法确认当前监控状态' : collector?.state === 'no_data' ? '尚无采集记录' : '数据不新鲜或未提供');
  $('sample-time').title = finite(last) ? date(last) : '';
  text('sample-time', finite(last) ? new Date(last * 1000).toLocaleTimeString('zh-CN',
    { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' }) : '—');
  text('sample-age', age === null ? '暂无采样时间' : age < -2 ? '采样时间异常' : `${elapsed(Math.max(0, age))}前 · 本地时区`);

  const incidents = (snapshot?.incidents || []).slice(0, 100);
  const open = incidents.filter(i => !finite(i.recovered_at) && !i.end_reason).length;
  text('incident-count', fresh ? String(open) : '未知');
  const recovered = incidents.reduce((latest, i) =>
    i.end_reason === 'recovered' && finite(i.recovered_at) ? Math.max(latest, i.recovered_at) : latest, -Infinity);
  const showRecovery = fresh && !open && finite(recovered);
  const note = '仅计快照内事件';
  text('incident-note', showRecovery ? `最近恢复 ${shortWhen(recovered)} · ${note}` : note);
  $('incident-note').title = showRecovery ? date(recovered) : '';
  const byId = new Map<string, Sample>();
  for (const sample of snapshot?.samples || []) if (!byId.has(sample.id)) byId.set(sample.id, sample);
  return { samples: Array.from(byId.values()).slice(0, 100), incidents, gaps: (snapshot?.gaps || []).slice(0, 100), fresh, recent };
}
