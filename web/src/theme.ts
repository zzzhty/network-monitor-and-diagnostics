type Theme = 'system' | 'dark' | 'light';
const key = 'nmd-theme';
function choice(value?: string | null): Theme {
  return value === 'light' || value === 'dark' ? value : 'system';
}
export function installTheme() {
  const buttons = document.querySelectorAll<HTMLButtonElement>('[data-theme-choice]');
  function apply(theme: Theme) {
    const root = document.documentElement;
    if (theme === 'system') delete root.dataset.theme;
    else root.dataset.theme = theme;
    buttons.forEach(button => button.setAttribute('aria-pressed', String(button.dataset.themeChoice === theme)));
  }
  try { apply(choice(localStorage.getItem(key))); } catch { apply('system'); }
  buttons.forEach(button => button.addEventListener('click', () => {
    const theme = choice(button.dataset.themeChoice);
    apply(theme);
    try { localStorage.setItem(key, theme); } catch { /* Private mode can deny storage. */ }
  }));
}
