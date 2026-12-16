const navigation = document.querySelector('#nav-disclosure');
const sidebarToggle = document.querySelector('.sidebar-toggle');
if (sidebarToggle) {
  const key = 'helpdesk.sidebar.collapsed';
  const setCollapsed = (collapsed) => {
    document.documentElement.dataset.sidebarCollapsed = String(collapsed);
    sidebarToggle.setAttribute('aria-expanded', String(!collapsed));
    const label = collapsed ? 'Perbesar sidebar' : 'Kecilkan sidebar';
    sidebarToggle.setAttribute('aria-label', label);
    sidebarToggle.title = label;
  };
  let collapsed = false;
  try { collapsed = localStorage.getItem(key) === 'true'; } catch { /* Storage may be unavailable in private or restricted browsers. */ }
  setCollapsed(collapsed);
  sidebarToggle.hidden = false;
  sidebarToggle.addEventListener('click', () => {
    const collapsed = document.documentElement.dataset.sidebarCollapsed !== 'true';
    setCollapsed(collapsed);
    try { localStorage.setItem(key, String(collapsed)); } catch { /* Resizing still works without storage. */ }
  });
}
for (const form of document.querySelectorAll('[data-ticket-decision]')) {
  const decision = form.querySelector('select[name="action"]');
  const note = form.querySelector('textarea[name="note"]');
  const update = () => { note.required = decision.value === 'reject'; };
  decision.addEventListener('change', update);
  update();
}
for (const button of document.querySelectorAll('[data-open-approval]')) {
  const dialog = document.getElementById(button.dataset.openApproval);
  button.addEventListener('click', () => dialog.showModal());
  dialog.querySelector('[data-close-approval]').addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => button.focus());
}
for (const button of document.querySelectorAll('[data-open-knowledge]')) {
  const dialog = document.getElementById(button.dataset.openKnowledge);
  if (!dialog) continue;
  button.addEventListener('click', () => dialog.showModal());
  for (const close of dialog.querySelectorAll('[data-close-knowledge]')) close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => button.focus());
}
for (const button of document.querySelectorAll('[data-open-application]')) {
  const dialog = document.getElementById(button.dataset.openApplication);
  if (!dialog) continue;
  button.addEventListener('click', () => dialog.showModal());
  for (const close of dialog.querySelectorAll('[data-close-application]')) close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => button.focus());
}
for (const button of document.querySelectorAll('[data-open-application-menu]')) {
  const dialog = document.getElementById(button.dataset.openApplicationMenu);
  if (!dialog) continue;
  button.addEventListener('click', () => dialog.showModal());
  for (const close of dialog.querySelectorAll('[data-close-application-menu]')) close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('close', () => button.focus());
}
for (const select of document.querySelectorAll('[data-knowledge-menu-app]')) {
  const form = select.closest('form');
  const input = form?.querySelector('[data-knowledge-menu-input]');
  if (!input) continue;
  const updateMenuOptions = () => {
    const suffix = select.value || 'none';
    const prefix = input.id === 'knowledge-create-menu' ? 'knowledge-menu-options-create-' : 'knowledge-menu-options-edit-';
    input.setAttribute('list', `${prefix}${suffix}`);
  };
  updateMenuOptions();
  select.addEventListener('change', () => {
    input.value = '';
    updateMenuOptions();
  });
}
for (const editor of document.querySelectorAll('[data-knowledge-editor]')) {
  const input = editor.querySelector('textarea');
  const preview = editor.querySelector('[data-knowledge-preview]');
  const update = () => {
    preview.replaceChildren();
    let rest = input.value;
    while (true) {
      const start = rest.indexOf('**');
      const end = start < 0 ? -1 : rest.indexOf('**', start + 2);
      if (end < 0) break;
      preview.append(document.createTextNode(rest.slice(0, start)));
      const strong = document.createElement('strong');
      strong.textContent = rest.slice(start + 2, end);
      preview.append(strong);
      rest = rest.slice(end + 2);
    }
    preview.append(document.createTextNode(rest || (input.value ? '' : 'Isi knowledge belum ditulis.')));
  };
  const bold = () => {
    if (input.disabled) return;
    const start = input.selectionStart;
    const end = input.selectionEnd;
    const selected = input.value.slice(start, end) || 'teks tebal';
    if (input.value.length + selected.length - (end - start) + 4 > input.maxLength) return;
    input.setRangeText(`**${selected}**`, start, end, 'select');
    input.focus();
    input.setSelectionRange(start + 2, start + 2 + selected.length);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  };
  editor.querySelector('[data-bold]').addEventListener('click', bold);
  input.addEventListener('keydown', event => {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'b') {
      event.preventDefault(); bold();
    }
  });
  input.addEventListener('input', update);
  update();
}
const desktop = matchMedia('(min-width: 1000px)');
function fitNavigation() {
  if (navigation) navigation.open = desktop.matches;
}
fitNavigation();
desktop.addEventListener('change', fitNavigation);

document.addEventListener('keydown', (event) => {
  if (event.key !== 'Escape' || document.querySelector('.approval-dialog[open]')) return;
  for (const details of document.querySelectorAll('details[open]')) {
    if (details === navigation && desktop.matches) continue;
    details.open = false;
    details.querySelector('summary')?.focus();
  }
});

document.addEventListener('click', (event) => {
  const account = document.querySelector('.account-menu');
  if (account?.open && !account.contains(event.target)) account.open = false;
});

document.addEventListener('change', (event) => {
  const input = event.target;
  if (!(input instanceof HTMLInputElement)) return;
  const row = input.closest('[data-permission-row]');
  if (!row) return;
  const read = row.querySelector('[name^="read_"]');
  const show = row.querySelector('[name^="show_"]');
  const edit = row.querySelector('[name^="edit_"]');
  if (input === read && !read.checked) {
    show.checked = false;
    edit.checked = false;
  } else if (input.checked) {
    read.checked = true;
  }
});

function showTicketError(message, field) {
  const approvalDialog = field?.closest('.approval-dialog[open]');
  return window.Swal.fire({
    title: 'Periksa kembali isian',
    text: message,
    icon: 'warning',
    confirmButtonText: 'OK',
    buttonsStyling: false,
    customClass: { confirmButton: 'button primary' },
    ...(approvalDialog && { target: approvalDialog, keydownListenerCapture: true }),
    returnFocus: !field,
    didClose: () => field?.focus(),
  });
}

document.addEventListener('invalid', (event) => {
  const field = event.target;
  if (!window.Swal || !field.form?.matches('[data-popup-validation]')) return;
  event.preventDefault();
  if (!window.Swal.isVisible()) showTicketError(field.validationMessage, field);
}, true);

function clearSubmitting(form) {
  form.removeAttribute('aria-busy');
  for (const button of form.querySelectorAll('button[data-submitting="true"]')) {
    button.disabled = false;
    delete button.dataset.submitting;
  }
}

document.addEventListener('submit', async (event) => {
  const form = event.target;
  if (!(form instanceof HTMLFormElement)) return;
  if (form.dataset.confirm && !confirm(form.dataset.confirm)) {
    event.preventDefault();
    return;
  }
  const usePopup = window.Swal && form.matches('[data-popup-validation]');
  if (usePopup) {
    event.preventDefault();
    if (form.getAttribute('aria-busy') === 'true') return;
  }
  const body = usePopup ? new URLSearchParams(new FormData(form, event.submitter)) : null;
  const status = document.querySelector('.submit-status');
  if (status) status.hidden = false;
  form.setAttribute('aria-busy', 'true');
  for (const button of form.querySelectorAll('button[type="submit"]:not(:disabled)')) {
    button.dataset.submitting = 'true';
    button.disabled = true;
  }
  if (!usePopup) return;

  let message = 'Pengiriman belum dapat dipastikan. Periksa status tiket sebelum mencoba lagi.';
  try {
    const response = await fetch(form.getAttribute('action'), { method: 'POST', body });
    if (response.redirected) {
      location.assign(response.url);
      return;
    }
    if (!response.ok && response.headers.get('content-type')?.includes('text/html')) {
      const error = new DOMParser().parseFromString(await response.text(), 'text/html');
      message = error.querySelector('[data-error-message]')?.textContent?.trim() || message;
    }
  } catch {
    // Keep the form while the user checks whether the request reached the server.
  }
  clearSubmitting(form);
  if (status) status.hidden = true;
  await showTicketError(message, event.submitter);
});

addEventListener('pageshow', () => {
  for (const form of document.forms) {
    clearSubmitting(form);
  }
  for (const status of document.querySelectorAll('.submit-status')) status.hidden = true;
});

