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
      </h2><Badge status={state} stale={!$view.fresh && group.length > 0}/>
    </div>
    <p class="muted">
      {#if group.length}
        {group.length} 项最近探测 · {state === 'failure' ? '存在失败探测，请检查证据' : state === 'success' ? '所列最近探测成功' : '当前结果不足以判断'}
      {:else}暂无对应路径的探测数据{/if}
    </p>
    <p class="muted">{path === 'system' ? '可能经过 TUN 或出口节点，不表示绕过代理。' : '仅表示指定代理端点路径，不代表全部系统流量。'}</p>
    {#if group.length}
      <ul class="path-probes">
        {#each group as item (item.id)}
          <li><span class="path-probe-id">{item.id || '未知探测'}</span><span class="path-probe-ms">{ms(item.timings?.total) || '未提供'}</span></li>
        {/each}
      </ul>
    {/if}
  </article>
{/each}
