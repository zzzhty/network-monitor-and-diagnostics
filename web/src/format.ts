export const finite = (n: unknown): n is number => typeof n === 'number' && Number.isFinite(n);
export const date = (s: unknown) => finite(s) ? new Date(s * 1000).toLocaleString('zh-CN', { hour12: false, timeZoneName: 'short' }) : '未知';
export const ms = (s: unknown) => finite(s) && s >= 0 ? (s * 1000).toFixed(1) + ' ms' : '';
export const pathName = (s?: string) => s === 'system' ? '系统默认路径' : s === 'proxy' ? '显式代理路径' : s === 'local' ? '本地被动观测' : '未知路径';
export function elapsed(s: unknown) {
  if (!finite(s) || s < 0) return '未知';
  const n = Math.floor(s);
  if (n < 60) return n + ' 秒';
  if (n < 3600) return Math.floor(n / 60) + ' 分 ' + n % 60 + ' 秒';
  return Math.floor(n / 3600) + ' 小时 ' + Math.floor(n % 3600 / 60) + ' 分';
}
export const rail = (status?: string) => status === 'success' ? 'ok' : status === 'failure' ? 'fail' : 'unknown';
