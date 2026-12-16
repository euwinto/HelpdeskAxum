const {test,expect} = require('@playwright/test');
const fs = require('node:fs');
test.skip(process.env.TEST_TS_REDESIGN !== 'true','Uses isolated dated UI fixtures');
test.setTimeout(180000);
async function login(page,reader=false) {
  await page.goto('/login');
  await page.getByLabel('Email',{exact:true}).fill(reader?'ts-ui-reader@example.test':'admin@example.test');
  await page.getByLabel('Password',{exact:true}).fill(reader?'Ts-ui-readonly!42':'Admin-e2e-password!42');
  await page.getByRole('button',{name:'Masuk ke workspace',exact:true}).click();
}
function metric(page,region,label) {
  return page.getByRole('region',{name:region,exact:true}).locator('.ts-metrics > div').filter({has:page.getByText(label,{exact:true})}).locator('.ts-metric-value');
}
async function dates(page) {
  await page.getByLabel('Dari tanggal',{exact:true}).fill('2026-01-02');
  await page.getByLabel('Sampai tanggal',{exact:true}).fill('2026-01-02');
  await page.getByRole('button',{name:'Terapkan filter',exact:true}).click();
}
test('manual summary, inclusive UTC+7 date boundaries and CSV share the same filters',async({page})=>{
  await login(page);await page.goto('/ts-helpdesk');
  await expect(metric(page,'Ringkasan catatan TS','Total catatan')).toHaveText('5');
  await expect(metric(page,'Ringkasan catatan TS','Troubleshooting tercatat')).toHaveText('3');
  await expect(metric(page,'Ringkasan catatan TS','Belum dilengkapi')).toHaveText('2');
  await expect(metric(page,'Ringkasan catatan TS','Aplikasi tercatat')).toHaveText('2');
  await page.getByLabel('Filter aplikasi',{exact:true}).selectOption({label:'UI-QA · Aplikasi uji tampilan'});
  await dates(page);
  await expect(page.locator('tbody tr')).toHaveCount(2);
  await expect(page.locator('tbody')).toContainText('Awal hari lokal');
  await expect(page.locator('tbody')).toContainText('Akhir hari lokal');
  await expect(page.locator('tbody')).not.toContainText('Sebelum periode lokal');
  await expect(page.locator('tbody')).not.toContainText('Setelah periode lokal');
  await expect(metric(page,'Ringkasan catatan TS','Total catatan')).toHaveText('2');
  await expect(metric(page,'Ringkasan catatan TS','Troubleshooting tercatat')).toHaveText('1');
  const downloadEvent=page.waitForEvent('download');
  await page.getByRole('link',{name:'Export laporan (CSV)',exact:true}).click();
  const csv=fs.readFileSync(await (await downloadEvent).path(),'utf8');
  expect(csv).toContain('Awal hari lokal');expect(csv).toContain('Akhir hari lokal');
  expect(csv).not.toContain('Sebelum periode lokal');expect(csv).not.toContain('Setelah periode lokal');expect(csv).not.toContain('ERP terfilter');
  const url=new URL(page.url());url.searchParams.set('page','999');await page.goto(url.toString());
  await expect(page.locator('tbody tr')).toHaveCount(2);
  await expect(page.getByRole('navigation',{name:'Halaman catatan TS'})).toContainText('Halaman 1');
  expect((await page.request.get('/ts-helpdesk?date_from=2026-02-29')).status()).toBe(422);
  expect((await page.request.get('/ts-helpdesk/export?date_from=2026-01-03&date_to=2026-01-02')).status()).toBe(422);
});
test('active/history summaries respect context and history filters by completion time',async({page})=>{
  await login(page);await page.goto('/ts-helpdesk/tickets');
  await expect(metric(page,'Ringkasan penanganan tiket','Tiket aktif')).toHaveText('3');
  await expect(metric(page,'Ringkasan penanganan tiket','Menunggu penanganan')).toHaveText('2');
  await expect(metric(page,'Ringkasan penanganan tiket','Sedang ditangani')).toHaveText('1');
  await expect(page.locator('tbody')).not.toContainText('Belum disetujui manajer');
  await dates(page);await expect(page.locator('tbody tr')).toHaveCount(3);
  await page.goto('/ts-helpdesk/history');await dates(page);
  await expect(metric(page,'Ringkasan penanganan tiket','Tiket selesai')).toHaveText('2');
  await expect(metric(page,'Ringkasan penanganan tiket','Diselesaikan oleh Anda')).toHaveText('2');
  await expect(page.locator('tbody tr').first()).toContainText('Selesai paling baru');
  await expect(page.locator('tbody')).toContainText('Selesai pagi');
  await expect(page.locator('tbody')).not.toContainText('Selesai di luar periode');
  expect((await page.request.get('/ts-helpdesk/history?date_from=2026-04-31')).status()).toBe(422);
});
test('list, form, detail and tabs reflow on phone and desktop with keyboard focus intact',async({page})=>{
  await login(page);
  await page.goto('/ts-helpdesk');
  await page.getByRole('row').filter({hasText:'Akhir hari lokal'}).getByRole('link',{name:'Detail',exact:true}).click();
  const detail=new URL(page.url()).pathname;
  await expect(page.getByRole('link',{name:'Lengkapi troubleshooting',exact:true})).toBeVisible();
  await expect(page.locator('.ts-audit')).toContainText('Administrator');
  await page.goto('/ts-helpdesk/new');
  await page.getByLabel('Trouble',{exact:true}).focus();await page.keyboard.press('Tab');
  await expect(page.getByLabel('Troubleshooting (opsional)',{exact:true})).toBeFocused();
  expect(await page.getByLabel('Troubleshooting (opsional)',{exact:true}).evaluate(el=>getComputedStyle(el).outlineStyle)).not.toBe('none');
  for(const width of [390,1440]) {
    await page.setViewportSize({width,height:1000});
    for(const [path,name] of [['/ts-helpdesk','list'],['/ts-helpdesk/new','form'],[detail,'detail'],['/ts-helpdesk/tickets','active'],['/ts-helpdesk/history','history']]) {
      await page.goto(path);
      expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),`${path} ${width}`).toBe(true);
      await page.screenshot({path:`.local/ts-redesign-${name}-${width}.png`,fullPage:true});
    }
  }
});
test('read-only users cannot edit and ticket summary counts only their own tickets',async({page})=>{
  await login(page,true);await page.goto('/ts-helpdesk');
  await expect(page.getByRole('link',{name:'+ Tambah catatan TS',exact:true})).toHaveCount(0);
  await expect(page.getByRole('link',{name:'Edit',exact:true})).toHaveCount(0);
  expect((await page.goto('/ts-helpdesk/new')).status()).toBe(403);
  await page.goto('/ts-helpdesk/tickets');
  await expect(metric(page,'Ringkasan penanganan tiket','Tiket aktif')).toHaveText('1');
  await expect(page.locator('tbody')).toContainText('Tiket siap milik Anda');
  await expect(page.locator('tbody')).not.toContainText('Tiket siap tim');
  await page.goto('/ts-helpdesk/history');await dates(page);
  await expect(metric(page,'Ringkasan penanganan tiket','Tiket selesai')).toHaveText('1');
  await expect(metric(page,'Ringkasan penanganan tiket','Diselesaikan oleh Anda')).toHaveText('0');
});
