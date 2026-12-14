<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import { date, elapsed, finite } from './format';
  let {view}: {view: Readable<View>} = $props();
</script>

{#each $view.incidents as incident}
  {@const recovered = finite(incident.recovered_at) && incident.end_reason === 'recovered'}
  {@const label = recovered ? '已观察到恢复' : incident.end_reason === 'observation_gap' ? '监控中断 · 结束未知' : $view.fresh ? '未记录恢复' : '当前未知 · 未记录恢复'}
  <article class="card">
    <div class="row-head">
      <h2>#{incident.id ?? '?'} · {incident.probe || '未知探测'}</h2>
      <span class="badge {recovered ? 'ok' : 'unknown'}">{label}</span>
    </div>
    <dl class="details">
      <div><dt>首次失败</dt><dd>{date(incident.first_failure)}</dd></div>
      <div><dt>恢复确认</dt><dd>{recovered ? date(incident.recovered_at) : '未知'}</dd></div>
      <div><dt>观测区间长度</dt><dd>{finite(incident.first_failure) && recovered ? elapsed(incident.recovered_at! - incident.first_failure) : '未确定'}</dd></div>
    </dl>
    <p class="muted">时间是探测观察边界，并非精确故障起止；监控中断不视为恢复。</p>
    <pre class="evidence">{JSON.stringify({ confirmed_at: date(incident.confirmed_at), last_success: date(incident.last_success), recovery_first: date(incident.recovery_first), end_reason: incident.end_reason ?? null, evidence: '连续失败达到事件记录阈值；根因未判定' }, null, 2)}</pre>
  </article>
{:else}
  <div class="empty">当前快照未记录事件；不等同于网络从未发生故障。</div>
{/each}
