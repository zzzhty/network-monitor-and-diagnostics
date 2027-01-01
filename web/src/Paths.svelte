<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import { ms, pathName, rail } from './format';
  import Badge from './Badge.svelte';
  let {view}: {view: Readable<View>} = $props();
</script>

{#each ['system', 'proxy'] as path}
  {@const group = $view.samples.filter(item => item.path === path)}
  {@const state = !$view.fresh || !group.length || !group.every($view.recent) ? undefined
    : group.some(item => item.status === 'failure') ? 'failure'
    : group.every(item => item.status === 'success') ? 'success' : undefined}
  <article class="card status-{rail(state)}">
    <div class="path-head">
      <h2>
        <svg class="tile" aria-hidden="true" viewBox="0 0 24 24">
          {#if path === 'system'}
            <path d="M6 19a4 4 0 0 1-1-8 7 7 0 0 1 14 0 4 4 0 0 1-1 8ZM12 15V8m-3 3 3-3 3 3"/>
          {:else}
            <path d="M2 7a17 17 0 0 1 20 0L12 20Z" fill="currentColor"/>
          {/if}
        </svg>
        {pathName(path)}
      </h2><Badge status={state} error={state === 'failure' && group.length === 1 ? group[0].error : undefined} stale={!$view.fresh && group.length > 0}/>
    </div>
    {#if group.length}
      <ul class="path-probes">
        {#each group as item (item.id)}
          <li>
            <span class="path-probe-id">{item.id || '未知探测'}</span>
            {#if group.length > 1 || !state}<Badge status={item.status} error={item.error} stale={!$view.recent(item)}/>{/if}
            <span class="path-probe-ms">{ms(item.timings?.total) || '未提供'}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">暂无探测数据</p>
    {/if}
    <details>
      <summary>{path === 'system' ? '可能经过代理' : '仅指定代理端点'}</summary>
      <p>{path === 'system' ? '系统默认路径可能经过 TUN、出口节点或系统代理，不代表直连。' : '此处只观察指定代理端点，不代表全部系统流量。'}成功仅限本组最近探测，样本过期时当前状态未知。</p>
    </details>
  </article>
{/each}
