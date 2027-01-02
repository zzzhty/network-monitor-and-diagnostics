<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import type { Gap } from './api';
  import { date, elapsed, finite } from './format';
  let {view}: {view: Readable<View>} = $props();
  const reason = (gap: Gap) => gap.reason === 'collector_restart' ? '采集器重启'
    : gap.reason === 'sleep_or_clock_jump' ? '休眠或时钟跳变' : gap.reason || '未知原因';
  const duration = (gap: Gap) => finite(gap.end) && finite(gap.start) ? gap.end - gap.start : null;
  const longRestart = (gap: Gap) => gap.reason === 'collector_restart' && (duration(gap) ?? 0) >= 180;
</script>

{#if $view.gaps.length}
  {@const first = $view.gaps[0]}
  <details>
    <summary>
      {#if $view.gaps.length === 1}
        {reason(first)} · {elapsed(duration(first))}
      {:else}
        {$view.gaps.length} 段空窗{$view.gaps.some(longRestart) ? ' · 含重启空窗 ≥ 3 分钟' : ''}
      {/if}
    </summary>
    {#each $view.gaps as gap}
      <p class={longRestart(gap) ? 'gap-long' : 'muted'}>{date(gap.start)} → {date(gap.end)} · {reason(gap)} · {elapsed(duration(gap))}</p>
    {/each}
  </details>
{:else}
  <p class="muted">快照未记录空窗 · 历史连续性未知</p>
{/if}
