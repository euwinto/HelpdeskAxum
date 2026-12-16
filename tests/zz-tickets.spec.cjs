const {test,expect}=require('@playwright/test');
const fs=require('node:fs');
const password='Ticket-workflow-test!42';
async function login(page,email='admin@example.test',pass='Admin-e2e-password!42'){
  await page.goto('/login');await page.getByLabel('Email',{exact:true}).fill(email);await page.getByLabel('Password',{exact:true}).fill(pass);await page.getByRole('button',{name:'Masuk ke workspace'}).click();await expect(page).not.toHaveURL(/\/login/);
}
async function token(page){return page.locator('header input[name=csrf]').first().inputValue();}
async function addUser(page,name,email,role,division="IT",job="STAFF"){
  await page.goto('/users/new');await page.getByLabel('Nama lengkap').fill(name);await page.getByLabel('Alamat email').fill(email);await page.getByLabel('Role',{exact:true}).selectOption({label:role});
  await page.getByLabel('Divisi',{exact:true}).selectOption({label:division==='AR'?'AR - Account Receivable':'IT - Information Technology'});
  await page.getByLabel('Jabatan',{exact:true}).selectOption({label:{STAFF:'STAFF - Staff',SPV:'SPV - Supervisor',MGR:'MGR - Manajer'}[job]});await page.getByLabel('Password awal').fill(password);await page.getByRole('button',{name:'Simpan user'}).click();
}
async function submit(page,app,title,kind='complaint'){
  await page.goto('/tickets/new');await page.getByLabel('Aplikasi',{exact:true}).selectOption(app);await page.getByLabel('Jenis pengajuan').selectOption(kind);await page.getByLabel('Judul tiket').fill(title);await page.getByLabel('Rincian permintaan atau keluhan').fill('Login gagal\n<script>window.__ticketXss=true</script>');await page.getByRole('button',{name:'Ajukan tiket',exact:true}).click();await expect(page).toHaveURL(/\/tickets\/\d+$/);return new URL(page.url()).pathname;
}
test('ticket request, sequential approvals, handling and immutable completed history',async({page,browser})=>{
  test.setTimeout(360000);const errors=[];page.on('pageerror',e=>errors.push(e.message));await login(page);
  await page.goto('/applications/new');await page.getByLabel('Kode aplikasi',{exact:true}).fill('TICKET-QA');await page.getByLabel('Nama aplikasi',{exact:true}).fill('Aplikasi workflow uji');await page.getByRole('button',{name:'Simpan aplikasi'}).click();
  const appEdit=await page.getByRole('row').filter({hasText:'TICKET-QA'}).getByRole('link',{name:'Edit aplikasi TICKET-QA'}).getAttribute('href');const app=appEdit.split('/')[2];
  await addUser(page,'Pemohon A QA','request-a@example.test','Pemohon Helpdesk','AR');
  await addUser(page,'Pemohon B QA','request-b@example.test','Pemohon Helpdesk','AR');
  await addUser(page,'SPV AR QA','spv-ar@example.test','SPV','AR','SPV');
  await addUser(page,'Manajer AR QA','manager-ar@example.test','Manajer Divisi','AR','MGR');
  await addUser(page,'SPV QA','spv@example.test','SPV','IT','SPV');
  await addUser(page,'Manajer QA','manager@example.test','Manajer','IT','MGR');
  await addUser(page,'Teknisi QA','technician@example.test','Teknisi');
  await addUser(page,'Teknisi Kedua QA','technician-two@example.test','Teknisi');
  for (const [division,supervisor,manager] of [
    ['Account Receivable','SPV AR QA (spv-ar@example.test)','Manajer AR QA (manager-ar@example.test)'],
    ['Information Technology','SPV QA (spv@example.test)','Manajer QA (manager@example.test)'],
  ]) {
    await page.goto('/divisions');
    await page.getByRole('row').filter({hasText:division}).getByRole('link',{name:'Edit'}).click();
    await page.getByLabel('SPV',{exact:true}).selectOption({label:supervisor});
    await page.getByLabel('Manajer',{exact:true}).selectOption({label:manager});
    await page.getByRole('button',{name:'Simpan',exact:true}).click();
  }
  const contexts=[];async function as(email){const c=await browser.newContext();contexts.push(c);const p=await c.newPage();p.on('pageerror',e=>errors.push(e.message));await login(p,email,password);return p;}
  const applicant=await as('request-a@example.test');const other=await as('request-b@example.test');const spv=await as('spv@example.test');const manager=await as('manager@example.test');const technician=await as('technician@example.test');const technicianTwo=await as('technician-two@example.test');
  const arSpv=await as('spv-ar@example.test');
  const arManager=await as('manager-ar@example.test');
  async function approve(actor,ticket) {
    await actor.goto(ticket);
    await actor.getByRole('button',{name:'Approval',exact:true}).click();
    await actor.getByRole('button',{name:'Simpan keputusan'}).click();
    await expect(actor.locator('.approval-dialog[open]')).toHaveCount(0);
  }
  async function openApproval(actor, queue, title) {
    await actor.goto(queue);
    const tabs = actor.getByRole('navigation',{name:'Pengajuan dan approval'});
    await expect(tabs.getByRole('link',{name:queue.endsWith('/spv')?'Approval SPV':'Approval Manajer',exact:true})).toHaveAttribute('aria-current','page');
    const row = actor.getByRole('row').filter({hasText:title});
    await expect(row.getByRole('link',{name:'Buka tiket'})).toHaveCount(0);
    await row.getByRole('button',{name:'Approval',exact:true}).click();
    return actor.getByRole('dialog',{name:title});
  }
  const ticket=await submit(applicant,app,'Keluhan login WMS QA');const id=ticket.split('/')[2];await expect(applicant.getByText('Menunggu SPV Divisi',{exact:true}).first()).toBeVisible();expect(await applicant.evaluate(()=>window.__ticketXss)).toBeUndefined();
  const applicantCsrf=await applicant.locator('header input[name=csrf]').inputValue();
  expect((await applicant.request.post('/tickets/decision',{maxRedirects:0,form:{id,action:'approve',note:'forged',csrf:applicantCsrf}})).status()).toBe(403);
  expect((await applicant.request.post('/tickets/work',{maxRedirects:0,form:{id,action:'resolve',note:'forged',csrf:applicantCsrf}})).status()).toBe(403);
  expect((await applicant.goto('/approvals/spv')).status()).toBe(403);expect((await applicant.goto('/approvals/manager')).status()).toBe(403);
  expect((await other.goto(ticket)).status()).toBe(404);await other.goto('/tickets');await expect(other.locator('tbody')).not.toContainText('Keluhan login WMS QA');
  await manager.goto(ticket);const managerCsrf=await token(manager);expect((await manager.request.post('/tickets/decision',{maxRedirects:0,form:{id,action:'approve',note:'skip',csrf:managerCsrf}})).status()).toBe(403);
  expect((await technician.request.get('/tickets')).status()).toBe(403);
  await technician.goto('/ts-helpdesk');
  const waitingTab = technician.getByRole('link',{name:'Menunggu Persetujuan',exact:true});
  await waitingTab.click();
  await expect(waitingTab).toHaveAttribute('aria-current','page');
  const waitingRow = technician.getByRole('row').filter({hasText:'Keluhan login WMS QA'});
  await expect(waitingRow).toContainText('Menunggu SPV Divisi');
  await expect(waitingRow).toContainText('SPV AR QA');
  expect((await applicant.request.get('/ts-helpdesk/waiting')).status()).toBe(403);
  await waitingRow.getByRole('link',{name:'Buka tiket'}).click();
  await expect(technician).toHaveURL(new RegExp('/ts-helpdesk/tickets/'+id+'$'));
  await expect(technician.getByRole('heading',{name:'Penanganan HD-'+id.padStart(6,'0')})).toBeVisible();
  const techCsrf=await token(technician);expect((await technician.request.post('/tickets/work',{maxRedirects:0,form:{id,action:'start',csrf:techCsrf}})).status()).toBe(422);
  await spv.goto('/approvals/spv');
  await expect(spv.locator('tbody')).not.toContainText('Keluhan login WMS QA');
  await arManager.goto(ticket);
  await expect(arManager.getByRole('button',{name:'Approval',exact:true})).toHaveCount(0);
  let decision = await openApproval(arSpv,'/approvals/spv','Keluhan login WMS QA');
  await decision.getByRole('button',{name:'Batal'}).click();
  await expect(decision).not.toBeVisible();
  decision = await openApproval(arSpv,'/approvals/spv','Keluhan login WMS QA');
  await decision.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(arSpv).toHaveURL(/[/]approvals[/]spv[?]notice=saved$/);
  await technician.goto('/ts-helpdesk/waiting');
  await expect(waitingRow).toContainText('Menunggu Manajer Divisi');
  await expect(waitingRow).toContainText('Manajer AR QA');
  decision = await openApproval(arManager,'/approvals/manager','Keluhan login WMS QA');
  await decision.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(arManager).toHaveURL(/[/]approvals[/]manager[?]notice=saved$/);
  await manager.goto('/approvals/manager');
  await expect(manager.locator('tbody')).not.toContainText('Keluhan login WMS QA');
  decision = await openApproval(spv,'/approvals/spv','Keluhan login WMS QA');
  const spvCsrf = await token(spv);
  expect((await spv.request.post('/tickets/decision',{maxRedirects:0,form:{id,action:'approve',note:'bad csrf',csrf:'bad'}})).status()).toBe(403);
  await decision.getByLabel('Catatan approval').fill('Disetujui SPV untuk diteruskan');
  await decision.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(spv).toHaveURL(/[/]approvals[/]spv[?]notice=saved$/);
  expect((await spv.request.post('/tickets/decision',{maxRedirects:0,form:{id,action:'approve',note:'repeat',csrf:spvCsrf}})).status()).toBe(403);
  decision = await openApproval(manager,'/approvals/manager','Keluhan login WMS QA');
  await decision.getByLabel('Catatan approval').fill('Disetujui Manajer IT');
  await decision.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(manager).toHaveURL(/[/]approvals[/]manager[?]notice=saved$/);
  await technician.goto('/ts-helpdesk/waiting');
  await expect(waitingRow).toHaveCount(0);
  await technician.goto('/ts-helpdesk');await technician.getByRole('navigation',{name:'Bagian TS Helpdesk'}).getByRole('link',{name:'Tiket aktif',exact:true}).click();await technician.getByRole('row').filter({hasText:'Keluhan login WMS QA'}).getByRole('link',{name:'Buka tiket'}).click();await technician.getByRole('button',{name:'Ambil penanganan'}).click();await expect(technician.getByText('Dalam penanganan',{exact:true}).first()).toBeVisible();
  await technicianTwo.goto(ticket);const techTwoCsrf=await technicianTwo.locator('header input[name=csrf]').inputValue();expect((await technicianTwo.request.post('/tickets/work',{maxRedirects:0,form:{id,action:'resolve',note:'not assigned',csrf:techTwoCsrf}})).status()).toBe(422);
  expect((await technician.request.post('/tickets/work',{maxRedirects:0,form:{id,action:'resolve',note:'',csrf:techCsrf}})).status()).toBe(422);
  await technician.getByLabel('Troubleshooting dan hasil penyelesaian').fill('Reset koneksi\nLogin berhasil setelah verifikasi');await technician.getByRole('button',{name:'Selesaikan tiket',exact:true}).click();await expect(technician.getByRole('heading',{name:'Hasil penyelesaian'})).toBeVisible();await expect(technician.locator('.ticket-timeline li')).toHaveCount(7);
  await expect(technician.getByRole('navigation',{name:'Pengajuan dan approval'})).toHaveCount(0);
  await expect(technician).toHaveURL(new RegExp('/ts-helpdesk/tickets/'+id+'$'));
  await technician.getByRole('link',{name:'Lihat Catatan TS'}).click();
  await expect(technician.getByRole('link',{name:'Tiket HD-'+id.padStart(6,'0')})).toHaveAttribute('href','/ts-helpdesk/tickets/'+id);
  await expect(technician.getByText('Reset koneksi\nLogin berhasil setelah verifikasi',{exact:true})).toBeVisible();
  await technician.goto('/ts-helpdesk?q=Keluhan+login+WMS+QA');
  await expect(technician.getByRole('row').filter({hasText:'Keluhan login WMS QA'})).toHaveCount(1);
  await technician.goto('/ts-helpdesk/tickets/'+id);
  await expect(technician.getByRole('heading',{name:'Riwayat aktivitas'})).toBeVisible();
  const timeline = technician.locator('.ticket-timeline');
  for (const stage of ['SPV Divisi', 'Manajer Divisi', 'SPV IT', 'Manajer IT']) {
    await expect(timeline.locator('.ticket-event-approved').filter({hasText: 'Disetujui oleh '+stage})).toHaveCount(1);
  }
  expect((await technician.request.post('/tickets/work',{maxRedirects:0,form:{id,action:'resolve',note:'overwrite',csrf:techCsrf}})).status()).toBe(422);
  await technician.goto('/ts-helpdesk/tickets');await expect(technician.locator('tbody')).not.toContainText('Keluhan login WMS QA');await technician.getByRole('navigation',{name:'Bagian TS Helpdesk'}).getByRole('link',{name:'Riwayat selesai',exact:true}).click();await expect(technician.locator('tbody')).toContainText('Keluhan login WMS QA');
  await applicant.goto(ticket);await expect(applicant.getByText('Reset koneksi\nLogin berhasil setelah verifikasi',{exact:true}).first()).toBeVisible();await expect(applicant.locator('.ticket-timeline')).toContainText('SPV QA');await expect(applicant.locator('.ticket-timeline')).toContainText('Manajer QA');await expect(applicant.locator('.ticket-timeline')).toContainText('Teknisi QA');
  const rejected=await submit(applicant,app,'Permintaan ditolak SPV QA','request');const rejectId=rejected.split('/')[2];await arSpv.goto(rejected);const rejectCsrf=await token(arSpv);
  expect((await arSpv.request.post('/tickets/decision',{maxRedirects:0,form:{id:rejectId,action:'reject',note:'',csrf:rejectCsrf}})).status()).toBe(422);
  await arSpv.getByRole('button',{name:'Approval',exact:true}).click();
  await arSpv.getByLabel('Keputusan',{exact:true}).selectOption('reject');await expect(arSpv.getByLabel('Catatan approval')).toHaveAttribute('required','');
  const invalidForm = arSpv.getByRole('dialog', {name:'Periksa kembali isian'});
  await arSpv.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(invalidForm).toBeVisible();
  await invalidForm.getByRole('button',{name:'OK'}).click();
  await expect(arSpv.getByLabel('Catatan approval')).toBeFocused();
  await arSpv.getByLabel('Catatan approval').fill('   ');
  await arSpv.getByRole('button',{name:'Simpan keputusan'}).click();
  await expect(invalidForm).toContainText('Alasan penolakan dan penyelesaian wajib diisi');
  await invalidForm.getByRole('button',{name:'OK'}).click();
  await expect(arSpv.getByLabel('Catatan approval')).toHaveValue('   ');
  await arSpv.getByLabel('Catatan approval').fill('Informasi belum lengkap');await arSpv.getByRole('button',{name:'Simpan keputusan'}).click();await expect(arSpv.getByText('Ditolak SPV Divisi',{exact:true}).first()).toBeVisible();
  await applicant.goto(rejected);await expect(applicant.locator('.ticket-timeline')).toContainText('Informasi belum lengkap');
  const same=await submit(applicant,app,'Pengujian pemisahan approver QA');
  const sameId=same.split('/')[2];
  await page.goto(same);
  const adminCsrf=await token(page);
  expect((await page.request.post('/tickets/decision',{maxRedirects:0,form:{id:sameId,action:'approve',note:'unassigned',csrf:adminCsrf}})).status()).toBe(403);
  await approve(arSpv,same);
  await approve(arManager,same);
  await approve(spv,same);
  await manager.goto(same);await manager.getByRole('button',{name:'Approval',exact:true}).click();await manager.getByLabel('Keputusan',{exact:true}).selectOption('reject');await manager.getByLabel('Catatan approval').fill('Ditolak Manajer untuk revisi kebutuhan');await manager.getByRole('button',{name:'Simpan keputusan'}).click();await expect(manager.getByText('Ditolak Manajer IT',{exact:true}).first()).toBeVisible();
  const race=await submit(applicant,app,'Pengujian keputusan ganda QA');
  const raceId=race.split('/')[2];
  const arSpvCsrf=await token(arSpv);
  const decisions=await Promise.all([1,2].map(()=>arSpv.request.post('/tickets/decision',{maxRedirects:0,form:{id:raceId,action:'approve',note:'once only',csrf:arSpvCsrf}})));
  expect(decisions.map(r=>r.status()).sort()).toEqual([303,403]);
  await arSpv.goto(race);
  await expect(arSpv.locator('.ticket-timeline li')).toHaveCount(2);
  await page.goto('/divisions');
  await page.getByRole('row').filter({hasText:'Account Receivable'}).getByRole('link',{name:'Edit'}).click();
  await page.getByLabel('Manajer',{exact:true}).selectOption('0');
  await page.getByRole('button',{name:'Simpan',exact:true}).click();
  const spvOnly = await submit(applicant,app,'Pengajuan divisi tanpa manajer QA');
  await approve(arSpv,spvOnly);
  await expect(arSpv.getByText('Menunggu SPV IT',{exact:true}).first()).toBeVisible();
  await arManager.goto('/approvals/manager');
  await expect(arManager.locator('tbody')).not.toContainText('Pengajuan divisi tanpa manajer QA');
  await spv.goto('/approvals/spv');
  await expect(spv.locator('tbody')).toContainText('Pengajuan divisi tanpa manajer QA');
  await page.goto(appEdit);expect((await page.request.post('/applications/delete',{maxRedirects:0,form:{id:app,csrf:adminCsrf}})).status()).toBe(422);
  await page.getByLabel('Aplikasi aktif',{exact:true}).uncheck();await page.getByRole('button',{name:'Simpan aplikasi'}).click();expect((await applicant.request.post('/tickets/save',{maxRedirects:0,form:{application_id:app,kind:'request',title:'inactive',description:'Rejected',csrf:applicantCsrf}})).status()).toBe(422);
  await applicant.goto('/tickets');await applicant.getByLabel('Cari tiket',{exact:true}).fill('Keluhan login WMS QA');await applicant.getByLabel('Filter status').selectOption('resolved');await applicant.getByRole('button',{name:'Terapkan filter'}).click();await expect(applicant.locator('tbody tr')).toHaveCount(1);await applicant.getByRole('link',{name:'Reset',exact:true}).click();
  fs.mkdirSync('.local/screenshots',{recursive:true});
  for(const width of [375,768,1024,1440]){await page.setViewportSize({width,height:900});for(const [route,name]of[['/tickets','ticket-list'],['/ts-helpdesk/waiting','ticket-waiting'],['/approvals/spv','approval-spv'],['/approvals/manager','approval-manager'],['/ts-helpdesk/tickets','tickets-active'],['/ts-helpdesk/history','tickets-history'],[ticket,'ticket-resolved'],['/tickets/new','ticket-form']]){await page.goto(route);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),`${name} ${width}`).toBeTruthy();await page.screenshot({path:`.local/screenshots/${name}-${width}.png`,fullPage:true});}}
  for(const c of contexts)await c.close();expect(errors).toEqual([]);
});
