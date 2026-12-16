use crate::{
    models::*,
    views::{csrf, delete_form},
};
use leptos::prelude::*;

pub fn formatted(value: &str) -> impl IntoView + use<> {
    let mut parts = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find("**") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("**") else { break };
        parts.push(rest[..start].to_owned().into_any());
        parts.push(view! {<strong>{after[..end].to_owned()}</strong>}.into_any());
        rest = &after[end + 2..];
    }
    parts.push(rest.to_owned().into_any());
    parts.collect_view()
}
fn content_preview(value: &str, limit: usize) -> String {
    let compact = value.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut preview = compact.chars().take(limit).collect::<String>();
    if compact.chars().count() > limit {
        preview.push('…');
    }
    preview
}
fn page_url(q: &TroubleQuery, page: i64) -> String {
    let mut u = url::Url::parse("http://localhost/knowledge").expect("static URL");
    u.query_pairs_mut()
        .append_pair("page", &page.to_string())
        .append_pair("q", &q.q)
        .append_pair("application_id", &q.application_id.unwrap_or(0).to_string());
    format!("/knowledge?{}", u.query().unwrap_or_default())
}
pub fn list(who: &Identity, list: KnowledgeList) -> impl IntoView {
    let edit = who.can_edit("/knowledge");
    let empty = list.rows.is_empty();
    let no_apps = !list.applications.iter().any(|a| a.active);
    let apps=list.applications.iter().cloned().map(|a|view!{<option value=a.id selected=list.query.application_id==Some(a.id)>{format!("{} - {}",a.code,a.name)}</option>}).collect_view();
    let menu_lists=list.applications.iter().map(|a|{let app_id=a.id;let options=list.menus.iter().filter(|m|m.application_id==app_id).map(|m|view!{<option value=m.name.clone()/>}).collect_view();view!{<datalist id=format!("knowledge-menu-options-create-{app_id}")>{options}</datalist>}}).collect_view();
    let modal_apps = list
        .applications
        .into_iter()
        .filter(|a| a.active)
        .map(|a| view! {<option value=a.id>{format!("{} - {}",a.code,a.name)}</option>})
        .collect_view();
    let token = who.csrf.clone();
    let rows=list.rows.into_iter().map(|k|{
        let content=k.content.clone();
        let long_content=content.split_whitespace().collect::<Vec<_>>().join(" ").chars().count()>180;
        let preview=content_preview(&content,180);
        let delete_label=format!("Hapus knowledge '{}'?",k.title);
        view!{
        <tr><td class="knowledge-title" data-label="Judul"><a href=format!("/knowledge/{}",k.id)>{k.title}</a></td><td data-label="Aplikasi"><strong>{k.application_code}</strong><small class="cell-note">{k.application_name}</small></td>
        <td data-label="Menu">{k.menu.clone().unwrap_or_else(||"—".into())}</td><td class="knowledge-content-cell" data-label="Isi knowledge">{if long_content {view!{<p>{preview}</p>}.into_any()} else {formatted(&content).into_any()}}{long_content.then(||view!{<details class="knowledge-load-more"><summary>"Load more"</summary><div class="knowledge-body">{formatted(&content)}</div></details>})}</td>
        <td data-label="Dibuat oleh">{k.created_by}<small class="cell-note">{k.created_at}</small></td><td data-label="Diubah oleh">{k.updated_by}<small class="cell-note">{k.updated_at}</small></td>
        <td data-label="Tindakan"><div class="row-actions"><a class="text-button" href=format!("/knowledge/{}",k.id)>"Baca"</a>{edit.then(||view!{<a class="text-button" href=format!("/knowledge/{}/edit",k.id)>"Edit"</a>{delete_form("/knowledge/delete",k.id,&token,delete_label)}})}</div></td></tr>
    }}).collect_view();
    let prev = (list.page > 1).then(|| page_url(&list.query, list.page - 1));
    let next = (list.page * 50 < list.total).then(|| page_url(&list.query, list.page + 1));
    view! {
        <div class="toolbar"><p><strong>{list.total}</strong>" knowledge sesuai filter"</p>{edit.then(||view!{<button type="button" class="button primary" data-open-knowledge="knowledge-create-dialog" aria-haspopup="dialog" aria-controls="knowledge-create-dialog">"+ Tambah knowledge"</button>})}</div>
        {edit.then(||view!{<dialog class="panel knowledge-dialog" id="knowledge-create-dialog" aria-labelledby="knowledge-create-title">
            <form class="editor-form" action="/knowledge/save" method="post">{csrf(&who.csrf)}<input name="id" type="hidden" value="0"/>
                <div class="knowledge-dialog-heading"><div><span class="section-index">"01 / Panduan aplikasi"</span><h2 id="knowledge-create-title">"Tambah knowledge"</h2><p class="field-hint">"Isi panduan agar mudah dicari dan digunakan tim."</p></div><button type="button" class="button secondary" data-close-knowledge aria-label="Tutup modal">"Tutup"</button></div>
                <div class="field"><label for="knowledge-create-application">"Aplikasi"</label><select id="knowledge-create-application" name="application_id" required disabled=no_apps data-knowledge-menu-app><option value="" selected disabled>"Pilih aplikasi"</option>{modal_apps}</select></div>
                <div class="field"><label for="knowledge-create-menu">"Menu"</label><input id="knowledge-create-menu" name="menu" type="text" maxlength="120" required placeholder="Pilih menu atau ketik menu baru" disabled=no_apps data-knowledge-menu-input list="knowledge-menu-options-create-none"/><p class="field-hint">"Menu yang baru diketik akan otomatis ditambahkan ke master aplikasi saat Knowledge disimpan."</p>{menu_lists}</div>
                <div class="field"><label for="knowledge-create-title-input">"Judul knowledge"</label><input id="knowledge-create-title-input" name="title" required maxlength="200" disabled=no_apps/></div>
                <div class="field"><label for="knowledge-create-content">"Isi knowledge"</label><div class="knowledge-editor" data-knowledge-editor>
                    <div class="knowledge-tools" role="group" aria-label="Format isi knowledge"><button class="button secondary" type="button" data-bold disabled=no_apps aria-label="Bold teks yang dipilih"><strong>"Bold"</strong></button><span class="field-hint">"Pilih teks lalu klik Bold, atau tekan Ctrl+B / ⌘B."</span></div>
                    <textarea id="knowledge-create-content" name="content" rows="12" required maxlength="100000" disabled=no_apps aria-describedby="knowledge-create-hint"></textarea>
                    <p id="knowledge-create-hint" class="field-hint">"Maksimal 100.000 karakter. Bold ditandai dengan **teks**. Baris baru tetap tersimpan."</p>
                    <details class="knowledge-preview"><summary>"Pratinjau knowledge"</summary><div class="knowledge-body" data-knowledge-preview></div></details>
                </div></div>
                {no_apps.then(||view!{<p role="status" class="notice">"Belum ada aplikasi aktif. Tambahkan aplikasi terlebih dahulu."</p>})}
                <div class="form-actions"><button type="button" class="button secondary" data-close-knowledge>"Batal"</button><button class="button primary" type="submit" disabled=no_apps>"Simpan knowledge"</button></div>
            </form>
        </dialog>})}
        <section class="panel table-panel"><form method="get" action="/knowledge" class="search-form records-filters">
            <div class="field"><label for="knowledge-search">"Cari knowledge"</label><input id="knowledge-search" type="search" name="q" maxlength="100" value=list.query.q placeholder="Judul, isi, menu, atau aplikasi"/></div>
            <div class="field"><label for="knowledge-filter">"Filter aplikasi"</label><select id="knowledge-filter" name="application_id"><option value="0">"Semua aplikasi"</option>{apps}</select></div>
            <div class="filter-actions"><button class="button secondary" type="submit">"Terapkan filter"</button><a href="/knowledge" class="text-button">"Reset"</a></div>
        </form><p class="mobile-table-hint">"Daftar berubah menjadi kartu di layar sempit."</p>
        <div class="table-scroll knowledge-scroll" role="region" aria-label="Daftar knowledge" tabindex="0"><table class="records-table knowledge-table"><thead><tr><th scope="col">"Judul"</th><th scope="col">"Aplikasi"</th><th scope="col">"Menu"</th><th scope="col">"Isi knowledge"</th><th scope="col">"Pembuat / waktu dibuat"</th><th scope="col">"Pengubah / waktu diubah"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{rows}</tbody></table></div>
        {empty.then(||view!{<div class="empty-state"><h2>"Knowledge belum ditemukan"</h2><p>"Tambahkan knowledge pertama atau sesuaikan pencarian."</p></div>})}
        <nav class="records-pagination" aria-label="Halaman knowledge"><p>{format!("Halaman {} · waktu UTC+7",list.page)}</p><div class="row-actions">{prev.map(|u|view!{<a href=u class="button secondary">"Sebelumnya"</a>})}{next.map(|u|view!{<a href=u class="button secondary">"Berikutnya"</a>})}</div></nav></section>
    }
}
pub fn form(
    who: &Identity,
    row: Option<Knowledge>,
    apps: Vec<Application>,
    menus: Vec<KnowledgeMenu>,
) -> impl IntoView {
    let empty = apps.is_empty();
    let (id, app, menu, title, content) = row
        .map(|k| {
            (
                k.id,
                k.application_id,
                k.menu.unwrap_or_default(),
                k.title,
                k.content,
            )
        })
        .unwrap_or_default();
    let menu_lists=apps.iter().map(|a|{let app_id=a.id;let options=menus.iter().filter(|m|m.application_id==app_id).map(|m|view!{<option value=m.name.clone()/>}).collect_view();view!{<datalist id=format!("knowledge-menu-options-edit-{app_id}")>{options}</datalist>}}).collect_view();
    let options=apps.into_iter().map(|a|view!{<option value=a.id selected=a.id==app>{format!("{} · {}{}",a.code,a.name,if a.active{""}else{" (nonaktif)"})}</option>}).collect_view();
    let menu_list = if app > 0 {
        format!("knowledge-menu-options-edit-{app}")
    } else {
        "knowledge-menu-options-edit-none".into()
    };
    view! {
        <a href="/knowledge" class="back-link">"Kembali ke Knowledge"</a>
        {empty.then(||view!{<div role="status" class="notice">"Belum ada aplikasi aktif. Minta administrator menambahkan aplikasi terlebih dahulu."{who.can_edit("/applications").then(||view!{<a href="/applications/new" class="text-button">"Tambah aplikasi"</a>})}</div>})}
        <form class="panel editor-form ts-editor" action="/knowledge/save" method="post">{csrf(&who.csrf)}<input name="id" type="hidden" value=id/>
            <span class="section-index">"01 / Panduan aplikasi"</span><h2>"Judul dan isi knowledge"</h2>
            <div class="field"><label for="knowledge-application">"Aplikasi"</label><select id="knowledge-application" name="application_id" required disabled=empty data-knowledge-menu-app><option value="" disabled selected=app==0>"Pilih aplikasi"</option>{options}</select></div>
            <div class="field"><label for="knowledge-menu">"Menu"</label><input id="knowledge-menu" name="menu" type="text" maxlength="120" value=menu required placeholder="Pilih menu atau ketik menu baru" disabled=empty data-knowledge-menu-input list=menu_list/><p class="field-hint">"Menu yang baru diketik akan otomatis ditambahkan ke master aplikasi saat Knowledge disimpan."</p>{menu_lists}</div>
            <div class="field"><label for="knowledge-title">"Judul knowledge"</label><input id="knowledge-title" name="title" required maxlength="200" value=title disabled=empty/></div>
            <div class="field"><label for="knowledge-content">"Isi knowledge"</label><div class="knowledge-editor" data-knowledge-editor>
                <div class="knowledge-tools" role="group" aria-label="Format isi knowledge"><button class="button secondary" type="button" data-bold disabled=empty aria-label="Bold teks yang dipilih"><strong>"Bold"</strong></button><span class="field-hint">"Pilih teks lalu klik Bold, atau tekan Ctrl+B / ⌘B."</span></div>
                <textarea id="knowledge-content" name="content" rows="18" required maxlength="100000" disabled=empty aria-describedby="knowledge-hint">{content}</textarea>
                <p id="knowledge-hint" class="field-hint">"Maksimal 100.000 karakter. Bold ditandai dengan **teks**. Baris baru tetap tersimpan."</p>
                <details class="knowledge-preview"><summary>"Pratinjau knowledge"</summary><div class="knowledge-body" data-knowledge-preview></div></details>
            </div></div>
            <p class="field-hint">"Pembuat, pengubah, waktu dibuat dan waktu diubah dicatat otomatis."</p>
            <div class="form-actions"><a href="/knowledge" class="button secondary">"Batal"</a><button class="button primary" type="submit" disabled=empty>"Simpan knowledge"</button></div>
        </form>
    }
}
pub fn detail(who: &Identity, k: Knowledge) -> impl IntoView {
    view! {
        <div class="toolbar"><a href="/knowledge" class="back-link">"Kembali ke Knowledge"</a>{who.can_edit("/knowledge").then(||view!{<a href=format!("/knowledge/{}/edit",k.id) class="button primary">"Edit knowledge"</a>})}</div>
        <section class="panel record-summary"><span class="section-index">"Aplikasi"</span><h2>{format!("{} · {}",k.application_code,k.application_name)}</h2><dl>
            <div><dt>"Dibuat oleh"</dt><dd>{k.created_by}</dd></div><div><dt>"Waktu dibuat"</dt><dd>{k.created_at}" (UTC+7)"</dd></div>
            <div><dt>"Diubah oleh"</dt><dd>{k.updated_by}</dd></div><div><dt>"Waktu diubah"</dt><dd>{k.updated_at}" (UTC+7)"</dd></div>
        </dl></section><article class="panel record-note knowledge-article"><span class="section-index">{format!("Menu · {}",k.menu.clone().unwrap_or_else(||"Belum ditentukan".into()))}</span><h2>"Isi knowledge"</h2><div class="knowledge-body">{formatted(&k.content)}</div></article>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bold_is_rendered_without_interpreting_html() {
        Owner::new().with(|| {
            let html = formatted("**Penting**\n<script>alert(1)</script> **belum ditutup")
                .into_view()
                .to_html();
            assert!(html.contains("<strong>Penting</strong>"));
            assert!(!html.contains("<script>"));
            assert!(html.contains("&lt;script&gt;"));
            assert!(html.contains("**belum ditutup"));
        });
    }
}
