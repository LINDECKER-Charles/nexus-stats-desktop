'use strict';
for (const toggle of document.querySelectorAll('[data-reveal]')) {
  const input = document.getElementById(toggle.getAttribute('aria-controls'));
  toggle.addEventListener('click', () => {
    const visible = input.type === 'password';
    input.type = visible ? 'text' : 'password';
    const label = (visible ? 'Masquer' : 'Afficher') + ' le mot de passe';
    toggle.setAttribute('aria-label', label);
    toggle.setAttribute('aria-pressed', String(visible));
    toggle.title = label;
    input.focus({ preventScroll: true });
  });
}
const copy = document.querySelector('[data-copy]');
if (copy) {
  copy.addEventListener('click', async () => {
    const code = document.getElementById('pair-code');
    const status = document.getElementById('copy-status');
    try {
      await navigator.clipboard.writeText(code.textContent.trim());
      status.textContent = 'Code copié.';
    } catch {
      const selection = window.getSelection();
      selection.selectAllChildren(code);
      status.textContent = 'Code sélectionné. Copiez-le avec Ctrl+C ou le menu de votre appareil.';
    }
  });
}
