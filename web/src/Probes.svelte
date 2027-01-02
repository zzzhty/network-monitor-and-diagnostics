<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import type { Sample } from './api';
  import { date, finite, ms, pathName, rail } from './format';
  import Badge from './Badge.svelte';
  let {view}: {view: Readable<View>} = $props();
  const fields = [['dns', 'DNS'], ['connect', '连接'], ['tls', 'TLS'], ['first_byte', '首字节']];
  function total(sample: Sample) {
    const seconds = sample.timings?.total;
    return finite(seconds) && seconds >= 0 ? seconds : undefined;
  }
  const totals = $derived($view.samples.filter($view.recent).map(total).filter(finite));
  const scale = $derived(totals.length > 1 ? Math.max(...totals) : 0);
  // A numeric SVG width action avoids Svelte's generic attribute runtime in
  // the shipped bundle; no HTML string rendering is needed.
  function barWidth(rect: SVGRectElement, width: number) {
    const update = (value: number) => rect.setAttribute('width', String(value));
    update(width);
    return { update };
  }
  function passiveSummary(sample: Sample) {
    const flagged = (value: unknown) => value !== null && value !== undefined && value !== false && value !== '';
    const interfaces = flagged(sample.interface_observation_error) ? '接口观测有误'
      : Array.isArray(sample.interfaces) ? `接口 ${sample.interfaces.length} 个` : '接口未知';
    const routes = flagged(sample.route_observation_error) ? '路由观测有误'
      : !Array.isArray(sample.ipv4_default_routes) ? 'IPv4 默认路由未知'
      : sample.ipv4_default_routes.length ? '有 IPv4 默认路由' : '无 IPv4 默认路由';
    const services = flagged(sample.service_observation_error) ? '服务观测有误'
      : sample.services == null ? '服务观测未知' : '服务观测无报错';
    return [interfaces, routes, services].join(' · ');
  }
  function evidence(s: Sample) {
    return JSON.stringify({
      error: s.error ?? null, http_status: s.http_status ?? null, timings_seconds: s.timings || {},
      ...(s.type === 'passive' ? {
        synthetic: s.synthetic ?? null, platform: s.platform, interfaces: s.interfaces,
        interface_states: s.interface_states, interface_observation_error: s.interface_observation_error,
        route_observation_error: s.route_observation_error, services: s.services,
        service_observation_error: s.service_observation_error, ipv4_default_routes: s.ipv4_default_routes,
        route_fingerprint: s.route_fingerprint, macos_readonly: s.macos_readonly ?? null
      } : {})
    }, null, 2);
  }
</script>

{#if scale > 0}
  <p class="scale muted">近期样本 · 同一刻度 0 – {ms(scale)}</p>
{/if}
{#each $view.samples as sample (sample.id)}
  {@const stale = !$view.recent(sample)}
  {@const seconds = total(sample)}
  {@const stages = fields.filter(([key]) => ms(sample.timings?.[key]))}
  <article class="card status-{stale ? 'unknown' : rail(sample.status)}">
    <div class="row-head"><h2>{sample.id}</h2><Badge status={sample.status} error={sample.error} {stale}/></div>
    <div class="probe-reading">
      <div>
        <strong>{pathName(sample.path)}</strong> <span class="source-kind">{sample.type || '未知'}</span>
        <div class="muted">{date(sample.observed_at)}</div>
      </div>
      {#if scale > 0 && !stale && seconds !== undefined}
        <svg class="duration" aria-hidden="true" viewBox="0 0 100 8" preserveAspectRatio="none">
          <rect use:barWidth={seconds / scale * 100} height="8"/>
        </svg>
      {/if}
      <strong class="duration-value">{stale ? '历史' : ''}总耗时 {ms(seconds) || '未提供'}</strong>
    </div>
    {#if stages.length}
      <dl class="timings">
        {#each stages as [key, label]}
          <div><dt>{label}</dt><dd>{ms(sample.timings?.[key])}</dd></div>
        {/each}
      </dl>
    {/if}
    {#if sample.type === 'passive'}<p class="muted">{passiveSummary(sample)}</p>{/if}
    <details class="evidence-fold"><summary>原始证据</summary><pre class="evidence">{evidence(sample)}</pre></details>
  </article>
{:else}
  <div class="empty">暂无探测结果 · 状态未知</div>
{/each}
