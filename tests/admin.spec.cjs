const { test, expect } = require('@playwright/test');
const fs = require('node:fs');

const adminEmail = 'admin@example.test';
const adminPassword = 'Admin-e2e-password!42';
const userEmail = 'reader@example.test';
const userPassword = 'Reader-e2e-password!42';

async function login(page, email = adminEmail, password = adminPassword) {
  await page.goto('/login');
  await page.getByLabel('Email', { exact: true }).fill(email);
  await page.getByLabel('Password', { exact: true }).fill(password);
  await page.getByRole('button', { name: 'Masuk ke workspace' }).click();
  await expect(page).not.toHaveURL(/\/login/);
}

async function token(page) {
  return page.locator('main input[name="csrf"]').first().inputValue();
}

test('admin CRUD, read-only role, direct URL enforcement, responsive navigation, and persistence', async ({ page, browser }) => {
  test.setTimeout(Number(process.env.PW_ADMIN_TIMEOUT_MS || 180000));
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto('/users');
  await expect(page).toHaveURL(/\/login/);
  await login(page);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Ringkasan workspace');
  await expect(page.getByRole('navigation', { name: 'Menu utama' }).getByRole('link')).toHaveCount(10);

  await page.getByRole('navigation').getByRole('link', { name: /Master Role/ }).click();
  await page.getByRole('link', { name: 'Tambah role' }).click();
  await page.getByLabel('Nama role').fill('Role uji otomatis');
  await page.getByLabel('Deskripsi tanggung jawab').fill('Data khusus pengujian otomatis.');
  await page.getByRole('button', { name: 'Simpan role' }).click();
  await expect(page).toHaveURL(/\/roles\/\d+\/permissions/);
  const permissionURL = new URL(page.url()).pathname;
  const roleId = permissionURL.split('/')[2];
  await page.getByLabel('Tampilkan Ringkasan', { exact: true }).check();
  await expect(page.getByLabel('Baca Ringkasan', { exact: true })).toBeChecked();
  await page.getByLabel('Baca Master User', { exact: true }).check();
  await page.getByRole('button', { name: 'Simpan hak akses' }).click();
  await expect(page.getByRole('status').first()).toContainText('berhasil disimpan');

  await page.goto('/users/new');
  await page.getByLabel('Nama lengkap').fill('Pengguna uji otomatis');
  await page.getByLabel('Alamat email').fill(userEmail);
  await page.getByLabel('Role', { exact: true }).selectOption(roleId);
  await page.getByLabel('Password awal').fill(userPassword);
  await page.getByRole('button', { name: 'Simpan user' }).click();
  await expect(page.getByText(userEmail, { exact: true })).toBeVisible();
  const userRow = page.getByRole('row').filter({ hasText: userEmail });
  const editURL = await userRow.getByRole('link', { name: /Edit user/ }).getAttribute('href');
  const userId = editURL.split('/')[2];

  const readerContext = await browser.newContext();
  const reader = await readerContext.newPage();
  await login(reader, userEmail, userPassword);
  await expect(reader.getByRole('navigation').getByRole('link', { name: /Master User/ })).toHaveCount(0);
  await reader.goto('/users');
  await expect(reader.getByRole('heading', { level: 1 })).toHaveText('Master User');
  await expect(reader.getByRole('link', { name: 'Tambah user' })).toHaveCount(0);
  await expect(reader.getByRole('link', { name: /Edit user/ })).toHaveCount(0);
  const forbidden = await reader.goto('/users/new');
  expect(forbidden.status()).toBe(403);
  expect((await reader.goto('/roles')).status()).toBe(403);
  await reader.goto('/profile');
  const readerCsrf = await token(reader);
  const forged = await reader.request.post('/users/save', { form: {
    id: userId, name: 'Escalation attempt', email: userEmail, role_id: '1',
    password: '', active: 'on', csrf: readerCsrf,
  }});
  expect(forged.status()).toBe(403);

  await page.goto('/menus/new');
  await page.getByLabel('Nama menu').fill('Modul uji otomatis');
  await page.getByLabel('Alamat halaman').fill('/workspace/modul-uji');
  await page.getByLabel('Grup navigasi').fill('Workspace');
  await page.getByLabel('Urutan', { exact: true }).fill('15');
  await page.getByRole('button', { name: 'Simpan menu' }).click();
  const menuRow = page.getByRole('row').filter({ hasText: '/workspace/modul-uji' });
  await expect(menuRow).toBeVisible();
  const menuEditURL = await menuRow.getByRole('link', { name: 'Edit', exact: true }).getAttribute('href');
  await page.getByRole('navigation').getByRole('link', { name: /Modul uji otomatis/ }).click();
  await expect(page.getByText('Menu sudah tersedia. Konten modul ini belum dibuat.')).toBeVisible();
  expect((await reader.goto('/workspace/modul-uji')).status()).toBe(403);

  await page.goto(permissionURL);
  await page.getByLabel('Tampilkan Master User', { exact: true }).check();
  await page.getByRole('button', { name: 'Simpan hak akses' }).click();
  await reader.goto('/');
  await expect(reader.getByRole('navigation').getByRole('link', { name: /Master User/ })).toBeVisible();
  await page.goto(permissionURL);
  await page.getByLabel('Baca Master User', { exact: true }).uncheck();
  await expect(page.getByLabel('Tampilkan Master User', { exact: true })).not.toBeChecked();
  await page.getByRole('button', { name: 'Simpan hak akses' }).click();
  expect((await reader.goto('/users')).status()).toBe(403);

  await page.goto('/users');
  const adminCsrf = await token(page);
  const invalidCsrf = await page.request.post('/roles/save', { form: { id: '0', name: 'Forged', description: '', csrf: 'invalid' }});
  expect(invalidCsrf.status()).toBe(403);
  const protectedRole = await page.request.post('/roles/1/permissions', { form: { csrf: adminCsrf }});
  expect(protectedRole.status()).toBe(422);
  const ownDelete = await page.request.post('/users/delete', { form: { id: '1', csrf: adminCsrf }});
  expect(ownDelete.status()).toBe(422);
  const usedRole = await page.request.post('/roles/delete', { form: { id: roleId, csrf: adminCsrf }});
  expect(usedRole.status()).toBe(422);

  await page.goto(editURL);
  await page.getByLabel('Nama lengkap').fill('Pengguna uji diperbarui');
  await page.getByRole('button', { name: 'Simpan user' }).click();
  await expect(page.getByText('Pengguna uji diperbarui', { exact: true })).toBeVisible();
  await page.getByLabel('Cari user').fill('tidak-ada-hasil');
  await page.getByRole('button', { name: 'Cari', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'User tidak ditemukan' })).toBeVisible();
  await page.getByRole('link', { name: 'Reset', exact: true }).click();
  await expect(page.getByText(userEmail, { exact: true })).toBeVisible();

  fs.mkdirSync('.local/screenshots', { recursive: true });
  for (const width of [375, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto('/');
    if (width < 1000) {
      const navigation = page.locator('#nav-disclosure');
      await expect(navigation).not.toHaveAttribute('open', '');
      await navigation.getByText('Menu navigasi', { exact: true }).click();
      await expect(navigation).toHaveAttribute('open', '');
      await page.keyboard.press('Escape');
      await expect(navigation).not.toHaveAttribute('open', '');
      await expect(navigation.locator('summary')).toBeFocused();
    }
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBeTruthy();
    await page.screenshot({ path: `.local/screenshots/workspace-${width}.png`, fullPage: true });
    await page.goto(permissionURL);
    const layout = await page.evaluate(() => ({
      fits: document.documentElement.scrollWidth <= innerWidth,
      offenders: [...document.querySelectorAll('body *')]
        .filter(el => el.getBoundingClientRect().right > innerWidth + 1 && !el.closest('.table-scroll'))
        .map(el => `${el.tagName}.${el.className}: ${el.getBoundingClientRect().width}`),
    }));
    if (width === 375) {
      const table = page.getByRole('region', { name: 'Matriks hak akses role' });
      await table.evaluate(el => { el.scrollLeft = el.scrollWidth; });
      expect(await table.evaluate(el => el.scrollLeft > 0)).toBeTruthy();
      await page.getByLabel('Edit Master Menu', { exact: true }).check();
      await expect(page.getByLabel('Baca Master Menu', { exact: true })).toBeChecked();
      await page.getByLabel('Baca Master Menu', { exact: true }).uncheck();
    }
    await page.screenshot({ path: `.local/screenshots/permissions-${width}.png`, fullPage: true });
    expect(layout.fits, JSON.stringify(layout.offenders)).toBeTruthy();
  }
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto('/');
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: 'Langsung ke konten' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('main')).toBeFocused();
  await page.goto('/menus');
  await page.screenshot({ path: '.local/screenshots/master-menu.png', fullPage: true });
  await page.goto(permissionURL);
  await page.screenshot({ path: '.local/screenshots/permissions.png', fullPage: true });

  await page.goto(menuEditURL);
  await page.getByLabel('Nama menu').fill('Modul uji diubah');
  await page.getByLabel('Menu aktif', { exact: true }).uncheck();
  await page.getByRole('button', { name: 'Simpan menu' }).click();
  await expect(page.getByRole('row').filter({ hasText: '/workspace/modul-uji' })).toContainText('Nonaktif');
  expect((await page.goto('/workspace/modul-uji')).status()).toBe(404);

  await page.goto('/users');
  page.on('dialog', dialog => dialog.accept());
  await page.getByRole('row').filter({ hasText: userEmail }).getByRole('button', { name: /Hapus user/ }).click();
  await expect(page.getByText(userEmail, { exact: true })).toHaveCount(0);
  await reader.goto('/profile');
  await expect(reader).toHaveURL(/\/login/);

  await page.goto('/roles');
  await page.getByRole('row').filter({ hasText: 'Role uji otomatis' }).getByRole('link', { name: 'Edit', exact: true }).click();
  await page.getByLabel('Nama role').fill('Role uji diubah');
  await page.getByRole('button', { name: 'Simpan role' }).click();
  await page.getByRole('row').filter({ hasText: 'Role uji diubah' }).getByRole('button', { name: /Hapus role/ }).click();
  await expect(page.getByText('Role uji diubah', { exact: true })).toHaveCount(0);
  await page.goto('/menus');
  await page.getByRole('row').filter({ hasText: '/workspace/modul-uji' }).getByRole('button', { name: /Hapus menu/ }).click();
  await expect(page.getByText('/workspace/modul-uji', { exact: true })).toHaveCount(0);

  await page.goto('/profile');
  await page.locator('.account-menu summary').click();
  await page.keyboard.press('Escape');
  await expect(page.locator('.account-menu')).not.toHaveAttribute('open', '');
  await expect(page.locator('.account-menu summary')).toBeFocused();
  await page.getByLabel('Password saat ini', { exact: true }).fill(adminPassword);
  await page.getByLabel('Password baru', { exact: true }).fill('Changed-e2e-password!42');
  await page.getByLabel('Ulangi password baru').fill('Changed-e2e-password!42');
  await page.getByRole('button', { name: 'Perbarui password' }).click();
  await expect(page.getByRole('status').first()).toContainText('berhasil disimpan');
  await page.locator('.account-menu summary').click();
  await page.getByRole('button', { name: 'Keluar dari akun' }).click();
  await expect(page).toHaveURL(/\/login/);
  await page.getByLabel('Email', { exact: true }).fill(adminEmail);
  await page.getByLabel('Password', { exact: true }).fill('Password-yang-salah!42');
  await page.getByRole('button', { name: 'Masuk ke workspace' }).click();
  await expect(page.getByRole('status').first()).toContainText('Email atau password belum benar');
  await page.screenshot({ path: '.local/screenshots/login.png', fullPage: true });
  await login(page, adminEmail, 'Changed-e2e-password!42');
  await page.goto('/profile');
  await page.getByLabel('Password saat ini', { exact: true }).fill('Changed-e2e-password!42');
  await page.getByLabel('Password baru', { exact: true }).fill(adminPassword);
  await page.getByLabel('Ulangi password baru').fill(adminPassword);
  await page.getByRole('button', { name: 'Perbarui password' }).click();
  await expect(page.getByRole('status').first()).toContainText('berhasil disimpan');
  expect(errors).toEqual([]);
  await readerContext.close();
});
