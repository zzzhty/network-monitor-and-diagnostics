<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import { date, elapsed, finite } from './format';
  let {view}: {view: Readable<View>} = $props();
</script>

{#each $view.incidents as incident}
  {@const recovered = finite(incident.recovered_at) && incident.end_reason === 'recovered'}
  {@const label = recovered ? '已观察到恢复' : incident.end_reason === 'observation_gap' ? '监控中断 · 结束未知' : $view.fresh ? '未记录恢复' : '当前未知 · 未记录恢复'}
  <article class="card {recovered ? 'status-ok' : 'status-unknown'}">
    <div class="row-head">
      <h2>#{incident.id ?? '?'} · {incident.probe || '未知探测'}</h2>
      <span class="badge {recovered ? 'ok' : 'unknown'}">{label}</span>
    </div>
    <dl class="details">
      <div><dt>首次失败</dt><dd>{date(incident.first_failure)}</dd></div>
      <div><dt>恢复确认</dt><dd>{recovered ? date(incident.recovered_at) : '未知'}</dd></div>
      <div><dt>观测区间</dt><dd>{finite(incident.first_failure) && recovered ? elapsed(incident.recovered_at! - incident.first_failure) : '未确定'}</dd></div>
    </dl>
    <details class="evidence-fold"><summary>事件证据 · 根因未判定</summary>
      <dl class="details">
        <div><dt>上次成功</dt><dd>{date(incident.last_success)}</dd></div>
        <div><dt>连续失败达到阈值</dt><dd>{date(incident.confirmed_at)}</dd></div>
        <div><dt>首次观察到恢复</dt><dd>{date(incident.recovery_first)}</dd></div>
      </dl>
      <p class="muted">结束原因代码 · {incident.end_reason ?? '未记录'}</p>
    </details>
  </article>
{:else}
  <div class="empty">当前快照未记录事件；不等同于网络从未发生故障。</div>
{/each}
