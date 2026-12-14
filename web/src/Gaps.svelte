<script lang="ts">
  import type { Readable } from 'svelte/store';
  import type { View } from './read';
  import { date, elapsed, finite } from './format';
  let {view}: {view: Readable<View>} = $props();
</script>

{#each $view.gaps as gap}
  {@const reason = gap.reason === 'collector_restart' ? '采集器重启' : gap.reason === 'sleep_or_clock_jump' ? '休眠或时钟跳变' : gap.reason || '未知原因'}
  {@const span = finite(gap.end) && finite(gap.start) ? gap.end - gap.start : null}
  <p class={gap.reason === 'collector_restart' && finite(span) && span >= 180 ? 'gap-long' : 'muted'}>{date(gap.start)} → {date(gap.end)} · {reason} · {elapsed(span)}</p>
{:else}
  <p class="muted">当前快照未记录空窗；这不保证历史监控连续或网络正常。</p>
{/each}
