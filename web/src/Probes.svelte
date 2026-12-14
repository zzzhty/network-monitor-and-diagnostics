<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import type { Sample } from './api';
  import { date, ms, pathName, rail } from './format';
  import Badge from './Badge.svelte';
  let {view}: {view: Readable<View>} = $props();
  const fields = [['dns', 'DNS'], ['connect', '连接'], ['tls', 'TLS'], ['first_byte', '首字节'], ['total', '总计']];
  function passiveSummary(sample: Sample) {
    const flagged = (value: unknown) => value !== null && value !== undefined && value !== false && value !== '';
    const interfaces = Array.isArray(sample.interfaces) ? sample.interfaces.length : 0;
    const routes = Array.isArray(sample.ipv4_default_routes) && sample.ipv4_default_routes.length > 0;
    return `接口 ${interfaces} 个 · ${routes ? '有 IPv4 默认路由' : '无 IPv4 默认路由'} · ${flagged(sample.service_observation_error) ? '服务观测有误' : '服务观测无报错'} · ${flagged(sample.route_observation_error) ? '路由观测有误' : '路由观测无报错'}`;
  }
  function evidence(s: Sample) {
    return JSON.stringify({
      error: s.error ?? null, http_status: s.http_status ?? null, timings_seconds: s.timings || {},
      ...(s.type === 'passive' ? {
        synthetic: s.synthetic ?? false, platform: s.platform, interfaces: s.interfaces,
        interface_states: s.interface_states, interface_observation_error: s.interface_observation_error,
        route_observation_error: s.route_observation_error, services: s.services,
        service_observation_error: s.service_observation_error, ipv4_default_routes: s.ipv4_default_routes,
        route_fingerprint: s.route_fingerprint, macos_readonly: s.macos_readonly ?? null
      } : {})
    }, null, 2);
  }
</script>

{#each $view.samples as sample (sample.id)}
  {@const stale = !$view.recent(sample)}
  <article class="card status-{stale ? 'unknown' : rail(sample.status)}">
    <div class="row-head"><h2>{sample.id}</h2><Badge status={sample.status} {stale}/></div>
    <dl class="details">
      <div><dt>路径 / 类型</dt><dd>{pathName(sample.path)} / {sample.type || '未知'}</dd></div>
      <div><dt>观测时间</dt><dd>{date(sample.observed_at)}</dd></div>
      <div><dt>总耗时</dt><dd>{ms(sample.timings?.total) || '未提供'}</dd></div>
    </dl>
    <dl class="details timings">
      {#each fields as [key, label]}
        <div><dt>{label}</dt><dd>{ms(sample.timings?.[key])}</dd></div>
      {/each}
    </dl>
    {#if sample.type === 'passive'}<p class="muted">{passiveSummary(sample)}</p>{/if}
    <details class="evidence-fold"><summary>证据</summary><pre class="evidence">{evidence(sample)}</pre></details>
  </article>
{:else}
  <div class="empty">暂无探测结果。缺少数据不代表成功。</div>
{/each}
