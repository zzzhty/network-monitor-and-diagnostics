<script lang="ts">
  import { rail } from './format';
  let {status, stale = false, error}: {status?: string, stale?: boolean, error?: unknown} = $props();
  const labels = new Map(Object.entries({ success: '成功', failure: '失败', observed: '已观测', unknown: '未知', skipped: '已跳过' }));
  const errors = new Map(Object.entries({
    timeout: '超时', synthetic_timeout: '模拟超时', dns_error: 'DNS 解析错误',
    connect_error: '连接错误', tls_error: 'TLS 错误', tls_verify_error: 'TLS 验证错误',
    tool_missing: '缺少工具'
  }));
  const reason = $derived(typeof error === 'string' && status === 'failure' ? errors.get(error) : undefined);
</script>

<span class="badge {stale ? 'unknown' : rail(status)}">
  <svg class="status-icon" viewBox="0 0 14 14" width="14" height="14" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
    {#if stale}
      <circle cx="7" cy="7" r="4.4"/><path d="M7 4.3V7.1L9.1 8.3"/>
    {:else if status === 'success'}
      <path d="M3.2 7.3 5.7 9.8 10.8 4.2"/>
    {:else if status === 'failure'}
      <path d="M4 4 10 10M10 4 4 10"/>
    {:else}
      <path d="M5.2 5.5a1.9 1.9 0 1 1 3.1 1.5c-.6.4-1.1.8-1.1 1.6"/>
      <circle cx="7.2" cy="10" r=".5"/>
    {/if}
  </svg>{stale && status ? '当前未知 · 历史' : ''}{labels.get(status ?? '') ?? '未知'}{reason ? ` · ${reason}` : ''}
</span>
