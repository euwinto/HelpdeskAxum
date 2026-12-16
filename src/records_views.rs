use crate::{
    models::*,
    records::PAGE_SIZE,
    views::{csrf, delete_form, form_actions, status},
};
use leptos::prelude::*;

pub fn applications(
    who: &Identity,
    rows: Vec<Application>,
    menus: Vec<KnowledgeMenu>,
    query: String,
) -> impl IntoView {
    let edit = who.can_edit("/applications");
    let empty = rows.is_empty();
    let count = rows.len();
    let content=rows.into_iter().map(|app|{
        let edit_dialog=edit.then(||application_edit_dialog(who,&app));
        let app_menus=menus.iter().filter(|menu|menu.application_id==app.id).map(|menu|menu.name.clone()).collect();
        let menu_dialog=edit.then(||application_menu_dialog(who,&app,app_menus));
        view!{
        <tr><td><strong>{app.code.clone()}</strong></td><td>{app.name.clone()}</td><td>{status(app.active)}</td><td>{app.records}" catatan"</td><td><div class="row-actions">
            {menu_dialog}{edit_dialog}
            {(edit && app.records==0).then(||delete_form("/applications/delete",app.id,&who.csrf,format!("Hapus aplikasi {}?",app.code)))}</div></td></tr>
    }}).collect_view();
    view! {
        <div class="toolbar"><p><strong>{count}</strong>" aplikasi ditampilkan"</p>{edit.then(||view!{<a href="/applications/new" class="button primary">"+ Tambah aplikasi"</a>})}</div>
        <section class="panel table-panel"><form class="search-form" action="/applications" method="get"><label for="application-search">"Cari aplikasi"</label><div><input id="application-search" name="q" type="search" value=query maxlength="100" placeholder="Kode atau nama aplikasi"/><button class="button secondary" type="submit">"Cari"</button><a href="/applications" class="text-button">"Reset"</a></div></form>
            <p class="mobile-table-hint">"Geser tabel ke samping untuk melihat seluruh kolom."</p>
            <div class="table-scroll" role="region" aria-label="Daftar aplikasi" tabindex="0"><table><thead><tr><th scope="col">"Kode"</th><th scope="col">"Nama aplikasi"</th><th scope="col">"Status"</th><th scope="col">"Penggunaan"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{content}</tbody></table></div>
            {empty.then(||view!{<div class="empty-state"><h2>"Aplikasi belum ditemukan"</h2><p>"Tambahkan aplikasi pertama atau gunakan kata pencarian lain."</p></div>})}
            <p class="panel-footnote">"Aplikasi yang sudah dipakai dalam TS, Knowledge atau tiket tidak dapat dihapus. Nonaktifkan untuk menghentikan pemakaian pada catatan baru."</p>
        </section>
    }
}

fn application_menu_dialog(
    who: &Identity,
    app: &Application,
    menus: Vec<String>,
) -> impl IntoView + use<> {
    let dialog_id = format!("application-menus-{}", app.id);
    let title_id = format!("{dialog_id}-title");
    let name_id = format!("{dialog_id}-name");
    let empty = menus.is_empty();
    let items = menus
        .into_iter()
        .map(|name| view! {<li>{name}</li>})
        .collect_view();
    view! {
        <button type="button" class="text-button" data-open-application-menu=dialog_id.clone()
            aria-haspopup="dialog" aria-controls=dialog_id.clone()
            aria-label=format!("Kelola Menu aplikasi {}",app.code)>"Menu"</button>
        <dialog class="panel application-dialog" id=dialog_id aria-labelledby=title_id.clone()>
            <div class="knowledge-dialog-heading"><div><span class="section-index">{format!("{} / Menu aplikasi",app.code)}</span>
                <h2 id=title_id.clone()>{format!("Menu untuk {}",app.name)}</h2>
                <p class="field-hint">"Menu ini hanya terhubung ke aplikasi ini dan akan tersedia di form Knowledge."</p>
            </div><button type="button" class="button secondary" data-close-application-menu aria-label="Tutup modal">"Tutup"</button></div>
            <section class="application-menu-list"><h3>"Menu terdaftar"</h3>
                {empty.then(||view!{<p class="field-hint">"Belum ada menu untuk aplikasi ini."</p>})}
                {(!empty).then(||view!{<ul>{items}</ul>})}
            </section>
            <form action="/applications/menus/save" method="post" data-popup-validation>
                {csrf(&who.csrf)}<input type="hidden" name="application_id" value=app.id/>
                <div class="field"><label for=name_id.clone()>"Tambah menu aplikasi"</label>
                    <input id=name_id name="name" required maxlength="120" placeholder="Contoh: Laporan" autocomplete="off"/>
                </div>
                <div class="form-actions"><button type="button" class="button secondary" data-close-application-menu>"Batal"</button>
                    <button type="submit" class="button primary">"Tambah menu"</button></div>
            </form>
        </dialog>
    }
}

fn application_edit_dialog(who: &Identity, app: &Application) -> impl IntoView + use<> {
    let dialog_id = format!("application-edit-{}", app.id);
    let title_id = format!("{dialog_id}-title");
    let code_id = format!("{dialog_id}-code");
    let name_id = format!("{dialog_id}-name");
    view! {
        <button type="button" class="text-button" data-open-application=dialog_id.clone()
            aria-haspopup="dialog" aria-controls=dialog_id.clone()
            aria-label=format!("Edit aplikasi {}",app.code)>"Edit"</button>
        <dialog class="panel application-dialog" id=dialog_id aria-labelledby=title_id.clone()>
            <form action="/applications/save" method="post" data-popup-validation>
                {csrf(&who.csrf)}<input type="hidden" name="id" value=app.id/>
                <div class="knowledge-dialog-heading"><div><span class="section-index">"Master Aplikasi"</span>
                    <h2 id=title_id.clone()>{format!("Edit {}",app.code)}</h2>
                    <p class="field-hint">"Perubahan aplikasi langsung digunakan pada catatan baru."</p>
                </div><button type="button" class="button secondary" data-close-application aria-label="Tutup modal">"Tutup"</button></div>
                <div class="field"><label for=code_id.clone()>"Kode aplikasi"</label>
                    <input id=code_id name="code" value=app.code.clone() required maxlength="30" placeholder="Contoh: WMS" autocomplete="off"/>
                </div>
                <p class="field-hint">"Kode unik, maksimal 30 karakter. Huruf akan disimpan sebagai huruf besar."</p>
                <div class="field"><label for=name_id.clone()>"Nama aplikasi"</label>
                    <input id=name_id name="name" value=app.name.clone() required minlength="2" maxlength="120" autocomplete="off"/>
                </div>
                <label class="check-line"><input type="checkbox" name="active" checked=app.active/>"Aplikasi aktif"</label>
                <div class="form-actions"><button type="button" class="button secondary" data-close-application>"Batal"</button>
                    <button type="submit" class="button primary">"Simpan perubahan"</button></div>
            </form>
        </dialog>
    }
}

pub fn application_form(who: &Identity, row: Option<Application>) -> impl IntoView {
    let app = row.unwrap_or(Application {
        id: 0,
        code: String::new(),
        name: String::new(),
        active: true,
        records: 0,
    });
    view! {
        <a class="back-link" href="/applications">"Kembali ke Master Aplikasi"</a>
        <div class="editor-layout"><form class="panel editor-form" action="/applications/save" method="post">{csrf(&who.csrf)}<input type="hidden" name="id" value=app.id/>
            <span class="section-index">"01 / Identitas aplikasi"</span><h2>"Kode dan nama aplikasi"</h2>
            <div class="field"><label for="application-code">"Kode aplikasi"</label><input id="application-code" name="code" value=app.code required maxlength="30" placeholder="Contoh: WMS" autocomplete="off"/></div>
            <p class="field-hint">"Kode unik, maksimal 30 karakter. Huruf akan disimpan sebagai huruf besar."</p>
            <div class="field"><label for="application-name">"Nama aplikasi"</label><input id="application-name" name="name" value=app.name required minlength="2" maxlength="120" autocomplete="off"/></div>
            <label class="check-line"><input type="checkbox" name="active" checked=app.active/>"Aplikasi aktif"</label>
            {form_actions("/applications","Simpan aplikasi")}
        </form><aside class="editor-aside"><span class="section-index">"Digunakan pada TS Helpdesk"</span><h2>"Satu referensi untuk setiap aplikasi."</h2><p>"Aplikasi aktif dapat dipilih saat membuat catatan trouble. Catatan lama tetap tersimpan ketika aplikasi dinonaktifkan."</p></aside></div>
    }
}

fn preview(value: &str) -> String {
    let compact = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut text = compact.chars().take(130).collect::<String>();
    if compact.chars().count() > 130 {
        text.push('…');
    }
    text
}

fn page_url(query: &TroubleQuery, page: i64) -> String {
    let mut url = url::Url::parse("http://localhost/ts-helpdesk").expect("static URL");
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("page", &page.to_string());
        if !query.q.is_empty() {
            pairs.append_pair("q", &query.q);
        }
        if let Some(id) = query.application_id.filter(|id| *id > 0) {
            pairs.append_pair("application_id", &id.to_string());
        }
        if !query.date_from.is_empty() {
            pairs.append_pair("date_from", &query.date_from);
        }
        if !query.date_to.is_empty() {
            pairs.append_pair("date_to", &query.date_to);
        }
    }
    format!("{}?{}", url.path(), url.query().unwrap_or_default())
}

pub fn ts_summary(
    label: &'static str,
    items: Vec<(&'static str, i64, &'static str)>,
) -> impl IntoView {
    view! {<section class="ts-overview" aria-label=label><p class="ts-summary-caption">"Ringkasan sesuai filter"</p><dl class="ts-metrics">{items.into_iter().map(|(label,value,hint)|view!{<div><dt>{label}</dt><dd><span class="ts-metric-value">{value}</span><small>{hint}</small></dd></div>}).collect_view()}</dl></section>}
}

pub fn troubles(who: &Identity, list: TroubleList) -> impl IntoView {
    let edit = who.can_edit("/ts-helpdesk");
    let empty = list.records.is_empty();
    let count = list.records.len();
    let metrics = ts_summary(
        "Ringkasan catatan TS",
        vec![
            ("Total catatan", list.total, "Catatan dalam hasil pencarian"),
            (
                "Troubleshooting tercatat",
                list.documented,
                "Sudah memiliki catatan penanganan",
            ),
            (
                "Belum dilengkapi",
                list.total - list.documented,
                "Troubleshooting belum diisi",
            ),
            (
                "Aplikasi tercatat",
                list.represented_applications,
                "Aplikasi pada hasil pencarian",
            ),
        ],
    );
    let options=list.applications.into_iter().map(|app|view!{<option value=app.id selected=list.query.application_id==Some(app.id)>{format!("{} · {}{}",app.code,app.name,if app.active{""}else{" (nonaktif)"})}</option>}).collect_view();
    let content=list.records.into_iter().map(|record|view!{
        <tr><td><a href=format!("/ts-helpdesk/{}",record.id) class="text-button record-id">{format!("TS #{}",record.id)}</a>{record.ticket_id.map(|id|view!{<small class="cell-note">{format!("HD-{id:06}")}</small>})}<small class="cell-note">{record.created_at}</small></td>
        <td><strong>{record.application_code}</strong><small class="cell-note">{record.application_name}</small></td><td class="record-preview">{preview(&record.trouble)}</td>
        <td class="record-preview"><span class=if record.troubleshooting.is_empty(){"ts-completeness pending"}else{"ts-completeness documented"}>{if record.troubleshooting.is_empty(){"Belum dicatat"}else{"Tercatat"}}</span>{(!record.troubleshooting.is_empty()).then(||view!{<p class="ts-cell-preview">{preview(&record.troubleshooting)}</p>})}</td><td><strong>{record.created_by}</strong><small class="cell-note">{format!("Diubah: {}",record.updated_by)}</small><small class="cell-note">{record.updated_at}</small></td>
        <td><div class="row-actions"><a href=format!("/ts-helpdesk/{}",record.id) class="text-button">"Detail"</a>{(edit && record.ticket_id.is_none()).then(||view!{<a href=format!("/ts-helpdesk/{}/edit",record.id) class="text-button">"Edit"</a>})}{(edit && record.ticket_id.is_none()).then(||delete_form("/ts-helpdesk/delete",record.id,&who.csrf,format!("Hapus catatan TS #{}?",record.id)))}</div></td></tr>
    }).collect_view();
    let prev = (list.page > 1).then(|| page_url(&list.query, list.page - 1));
    let next = (list.page * PAGE_SIZE < list.total).then(|| page_url(&list.query, list.page + 1));
    let export_url = page_url(&list.query, 1).replacen("/ts-helpdesk?", "/ts-helpdesk/export?", 1);
    view! {
        {list.ticket_module.then(||crate::ticket_views::ts_tabs(who,"/ts-helpdesk"))}
        <div class="toolbar ts-intro"><div><span class="section-index">"Dokumentasi penanganan"</span><h2>"Catatan TS"</h2><p>"Telusuri kendala aplikasi dan langkah troubleshooting yang sudah dicatat."</p></div><div class="row-actions"><a href=export_url class="button secondary">"Export laporan (CSV)"</a>{edit.then(||view!{<a href="/ts-helpdesk/new" class="button primary">"+ Tambah catatan TS"</a>})}</div></div>
        {metrics}
        <section class="panel table-panel ts-list-panel"><form action="/ts-helpdesk" method="get" class="search-form records-filters ts-filters">
            <div class="field"><label for="ts-search">"Cari catatan"</label><input id="ts-search" name="q" type="search" value=list.query.q maxlength="100" placeholder="Trouble, troubleshooting, atau aplikasi"/></div>
            <div class="field"><label for="ts-application-filter">"Filter aplikasi"</label><select id="ts-application-filter" name="application_id"><option value="0">"Semua aplikasi"</option>{options}</select></div>
            <div class="field"><label for="ts-date-from">"Dari tanggal"</label><input id="ts-date-from" type="date" name="date_from" value=list.query.date_from/></div>
            <div class="field"><label for="ts-date-to">"Sampai tanggal"</label><input id="ts-date-to" type="date" name="date_to" value=list.query.date_to/></div>
            <div class="filter-actions"><button type="submit" class="button secondary">"Terapkan filter"</button><a href="/ts-helpdesk" class="text-button">"Reset"</a></div>
            <p class="ts-filter-note">"Periode berdasarkan waktu dibuat, UTC+7. Export mengikuti filter yang sama."</p>
        </form><div class="ts-table-caption"><h3>"Daftar catatan"</h3><span>{list.total}" catatan sesuai filter"</span></div><p class="mobile-table-hint">"Geser tabel ke samping untuk melihat seluruh kolom."</p>
        <div class="table-scroll" role="region" aria-label="Daftar catatan TS" tabindex="0"><table class="records-table ts-table"><thead><tr><th scope="col">"Catatan / waktu"</th><th scope="col">"Aplikasi"</th><th scope="col">"Trouble"</th><th scope="col">"Troubleshooting"</th><th scope="col">"Pencatat / pembaruan"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{content}</tbody></table></div>
        {empty.then(||view!{<div class="empty-state"><h2>"Catatan TS belum ditemukan"</h2><p>"Tambahkan catatan pertama atau sesuaikan filter pencarian."</p></div>})}
        <nav class="records-pagination" aria-label="Halaman catatan TS"><p>{format!("Halaman {} · {} catatan ditampilkan · waktu UTC+7",list.page,count)}</p><div class="row-actions">{prev.map(|url|view!{<a href=url class="button secondary">"Sebelumnya"</a>})}{next.map(|url|view!{<a href=url class="button secondary">"Berikutnya"</a>})}</div></nav>
        <p class="panel-footnote">"Kelengkapan troubleshooting menunjukkan isi catatan manual. Status penyelesaian tiket tersedia pada tab Tiket aktif dan Riwayat selesai."</p>
        </section>
    }
}

pub fn trouble_form(who: &Identity, row: Option<Trouble>, apps: Vec<Application>) -> impl IntoView {
    let empty = apps.is_empty();
    let record = row.unwrap_or(Trouble {
        ticket_id: None,
        id: 0,
        application_id: 0,
        application_code: String::new(),
        application_name: String::new(),
        trouble: String::new(),
        troubleshooting: String::new(),
        created_by: String::new(),
        updated_by: String::new(),
        created_at: String::new(),
        updated_at: String::new(),
    });
    let options=apps.into_iter().map(|app|view!{<option value=app.id selected=app.id==record.application_id>{format!("{} · {}{}",app.code,app.name,if app.active{""}else{" (nonaktif, catatan lama)"})}</option>}).collect_view();
    view! {
        <a class="back-link" href="/ts-helpdesk">"Kembali ke TS Helpdesk"</a>
        {empty.then(||view!{<div class="notice" role="status">"Belum ada aplikasi aktif. Minta administrator menambahkan aplikasi sebelum membuat catatan TS."{who.can_edit("/applications").then(||view!{<a href="/applications/new" class="text-button">"Tambah aplikasi"</a>})}</div>})}
        <div class="ts-editor-layout"><form action="/ts-helpdesk/save" method="post" class="panel editor-form ts-editor">{csrf(&who.csrf)}<input type="hidden" name="id" value=record.id/>
            <div class="ts-form-heading"><span class="section-index">"Dokumentasi TS"</span><h2>"Catatan penanganan"</h2><p>"Pilih aplikasi, jelaskan kendalanya, lalu catat pemeriksaan dan hasilnya."</p></div>
            <section class="ts-form-section"><h3>"01 / Aplikasi"</h3>
            <div class="field"><label for="record-application">"Aplikasi"</label><select id="record-application" name="application_id" required disabled=empty><option value="" disabled selected=record.application_id==0>"Pilih aplikasi"</option>{options}</select></div>
            </section><section class="ts-form-section"><h3>"02 / Kendala"</h3>
            <div class="field"><label for="record-trouble">"Trouble"</label><textarea id="record-trouble" name="trouble" rows="7" required maxlength="10000" disabled=empty placeholder="Apa yang terjadi? Pada proses atau layar mana? Sertakan pesan error bila ada.">{record.trouble}</textarea></div>
            </section><section class="ts-form-section"><h3>"03 / Pemeriksaan dan hasil"</h3>
            <div class="field"><label for="record-solution">"Troubleshooting (opsional)"</label><textarea id="record-solution" name="troubleshooting" rows="10" maxlength="20000" disabled=empty placeholder="Tuliskan langkah pemeriksaan, tindakan perbaikan, dan hasil pengujian.">{record.troubleshooting}</textarea></div>
            <p class="field-hint">"Troubleshooting dapat dilengkapi setelah pemeriksaan dilakukan. Pencatat dan waktu disimpan otomatis."</p>
            </section>
            <div class="form-actions"><a href="/ts-helpdesk" class="button secondary">"Batal"</a><button type="submit" class="button primary" disabled=empty>"Simpan catatan TS"</button></div>
        </form><aside class="ts-writing-guide"><span class="section-index">"Panduan pencatatan"</span><h2>"Bisa ditelusuri kembali."</h2><p>"Catatan yang jelas membantu petugas berikutnya memahami pemeriksaan yang sudah dilakukan."</p><dl><div><dt>"Kondisi kejadian"</dt><dd>"Tuliskan proses yang terganggu, waktu kejadian, dan pesan error yang terlihat."</dd></div><div><dt>"Langkah pemeriksaan"</dt><dd>"Urutkan tindakan yang dicoba agar pemeriksaan tidak diulang dari awal."</dd></div><div><dt>"Hasil pemeriksaan"</dt><dd>"Sebutkan hasil setelah perbaikan dan hal yang masih perlu ditindaklanjuti."</dd></div></dl>{who.can_read("/knowledge").then(||view!{<a href="/knowledge" class="text-button">"Cari referensi di Knowledge"</a>})}</aside></div>
    }
}

pub fn trouble_detail(who: &Identity, record: Trouble) -> impl IntoView {
    let edit = who.can_edit("/ts-helpdesk") && record.ticket_id.is_none();
    let documented = !record.troubleshooting.trim().is_empty();
    view! {
        <div class="toolbar"><a href="/ts-helpdesk" class="back-link">"Kembali ke TS Helpdesk"</a><div class="row-actions">{edit.then(||view!{<a href=format!("/ts-helpdesk/{}/edit",record.id) class="button primary">"Edit catatan TS"</a>})}{edit.then(||delete_form("/ts-helpdesk/delete",record.id,&who.csrf,format!("Hapus catatan TS #{}?",record.id)))}</div></div>
        <section class="panel record-summary ts-detail-heading"><div><span class="section-index">{format!("Catatan TS #{}",record.id)}</span><h2>{format!("{} · {}",record.application_code,record.application_name)}</h2>{record.ticket_id.map(|id|view!{<a href=format!("/ts-helpdesk/tickets/{id}") class="text-button">{format!("Tiket HD-{id:06}")}</a>})}</div><span class=if documented {"ts-completeness documented"}else{"ts-completeness pending"}>{if documented {"Troubleshooting tercatat"}else{"Troubleshooting belum diisi"}}</span></section>
        <div class="trouble-content ts-detail-content"><section class="panel record-note"><span class="section-index">"01 / Kendala"</span><h2>"Trouble"</h2><p class="record-text">{record.trouble}</p></section><section class="panel record-note ts-solution"><span class="section-index">"02 / Penanganan"</span><h2>"Troubleshooting"</h2><p class="record-text">{if !documented{"Troubleshooting belum dicatat.".into()}else{record.troubleshooting}}</p>{(edit && !documented).then(||view!{<a href=format!("/ts-helpdesk/{}/edit",record.id) class="button secondary">"Lengkapi troubleshooting"</a>})}</section></div>
        <section class="panel record-summary ts-audit"><span class="section-index">"Jejak pencatatan"</span><h2>"Pembuat dan pembaruan"</h2><dl><div><dt>"Dicatat oleh"</dt><dd>{record.created_by}</dd></div><div><dt>"Waktu pencatatan"</dt><dd>{record.created_at}" (UTC+7)"</dd></div><div><dt>"Terakhir diubah oleh"</dt><dd>{record.updated_by}</dd></div><div><dt>"Terakhir diubah"</dt><dd>{record.updated_at}" (UTC+7)"</dd></div></dl></section>
    }
}
