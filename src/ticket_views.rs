use crate::{
    models::*,
    tickets::{self, MANAGER, REQUESTS, SPV, WAITING},
    views::csrf,
};
use leptos::prelude::*;

pub fn ts_tabs(who: &Identity, active: &str) -> impl IntoView + use<> {
    let links = [
        ("/ts-helpdesk", "Catatan TS"),
        (WAITING, "Menunggu Persetujuan"),
        ("/ts-helpdesk/tickets", "Tiket aktif"),
        ("/ts-helpdesk/history", "Riwayat selesai"),
    ]
    .into_iter()
    .filter(|(path, _)| *path != WAITING || tickets::can_see_waiting(who))
    .map(|(href, label)| view! { <a href=href aria-current=(href==active).then_some("page")>{label}</a> })
    .collect_view();
    view! { <nav class="module-tabs" aria-label="Bagian TS Helpdesk">{links}</nav> }
}
fn request_tabs(who: &Identity, active: &'static str) -> impl IntoView + use<> {
    let links = [
        (REQUESTS, "Pengajuan Tiket"),
        (SPV, "Approval SPV"),
        (MANAGER, "Approval Manajer"),
    ]
    .into_iter()
    .filter(|(path, _)| who.can_read(path))
    .map(|(path, label)| {
        view! {
            <a href=path aria-current=(path == active).then_some("page")>{label}</a>
        }
    })
    .collect_view();
    view! { <nav class="panel module-tabs ticket-list-tabs" aria-label="Pengajuan dan approval">{links}</nav> }
}

fn route(context: &str) -> &'static str {
    match context {
        "spv" => SPV,
        "manager" => MANAGER,
        "waiting" => WAITING,
        "active" => "/ts-helpdesk/tickets",
        "history" => "/ts-helpdesk/history",
        _ => REQUESTS,
    }
}
fn page_url(q: &TicketQuery, context: &str, page: i64) -> String {
    let mut url = url::Url::parse("http://localhost").expect("static URL");
    url.set_path(route(context));
    url.query_pairs_mut()
        .append_pair("q", &q.q)
        .append_pair("application_id", &q.application_id.unwrap_or(0).to_string())
        .append_pair("status", &q.status)
        .append_pair("page", &page.to_string());
    if !q.date_from.is_empty() {
        url.query_pairs_mut().append_pair("date_from", &q.date_from);
    }
    if !q.date_to.is_empty() {
        url.query_pairs_mut().append_pair("date_to", &q.date_to);
    }
    format!("{}?{}", url.path(), url.query().unwrap_or_default())
}
fn approval_dialog(
    who: &Identity,
    ticket: &Ticket,
    return_to: &'static str,
) -> impl IntoView + use<> {
    let id = ticket.id;
    let dialog_id = format!("approval-{id}");
    let title_id = format!("{dialog_id}-title");
    let decision_id = format!("{dialog_id}-decision");
    let note_id = format!("{dialog_id}-note");
    let hint_id = format!("{dialog_id}-hint");
    let token = who.csrf.clone();
    let title = ticket.title.clone();
    let description = ticket.description.clone();
    let application = ticket.application.clone();
    let requester = ticket.requester_name.clone();
    let status = tickets::status_label(&ticket.status);
    view! {
        <button type="button" class="button secondary" data-open-approval=dialog_id.clone()
            aria-haspopup="dialog" aria-controls=dialog_id.clone()>"Approval"</button>
        <dialog class="panel approval-dialog" id=dialog_id aria-labelledby=title_id.clone()>
            <form method="post" action="/tickets/decision" data-ticket-decision data-popup-validation>
                <input type="hidden" name="csrf" value=token/>
                <input type="hidden" name="id" value=id/>
                <input type="hidden" name="return_to" value=return_to/>
                <p class="field-hint">{format!("HD-{id:06}")}" ? "{status}</p>
                <h2 id=title_id.clone()>{title}</h2>
                <p class="field-hint">{application}" ? "{requester}</p>
                <p class="record-text">{description}</p>
                <div class="field"><label for=decision_id.clone()>"Keputusan"</label>
                    <select id=decision_id name="action" required>
                        <option value="approve">"Setujui"</option><option value="reject">"Tolak"</option>
                    </select>
                </div>
                <div class="field"><label for=note_id.clone()>"Catatan approval"</label>
                    <textarea id=note_id name="note" rows="3" maxlength="2000" aria-describedby=hint_id.clone()></textarea>
                </div>
                <p id=hint_id class="field-hint">"Alasan wajib diisi jika menolak."</p>
                <div class="form-actions">
                    <button type="button" class="button secondary" data-close-approval>"Batal"</button>
                    <button type="submit" class="button primary">"Simpan keputusan"</button>
                </div>
            </form>
        </dialog>
    }
}

pub fn list(who: &Identity, list: TicketList) -> impl IntoView {
    let empty = list.rows.is_empty();
    let is_ts = matches!(list.context.as_str(), "active" | "history" | "waiting");
    let requests = list.context == "requests";
    let waiting = list.context == "waiting";
    let history = list.context == "history";
    let metrics = (is_ts && !waiting).then(|| {
        crate::records_views::ts_summary(
            "Ringkasan penanganan tiket",
            if history {
                vec![
                    (
                        "Tiket selesai",
                        list.total,
                        "Riwayat sesuai periode penyelesaian",
                    ),
                    (
                        "Aplikasi tercatat",
                        list.summary.applications,
                        "Aplikasi dalam hasil pencarian",
                    ),
                    (
                        "Diselesaikan oleh Anda",
                        list.summary.resolved_by_me,
                        "Berdasarkan petugas penyelesaian",
                    ),
                ]
            } else {
                vec![
                    ("Tiket aktif", list.total, "Sudah disetujui untuk ditangani"),
                    (
                        "Menunggu penanganan",
                        list.summary.ready,
                        "Disetujui dan belum dimulai",
                    ),
                    (
                        "Sedang ditangani",
                        list.summary.working,
                        "Proses pemeriksaan berjalan",
                    ),
                    (
                        "Aplikasi tercatat",
                        list.summary.applications,
                        "Aplikasi dalam hasil pencarian",
                    ),
                ]
            },
        )
    });
    let path = route(&list.context);
    let tabs = if is_ts {
        ts_tabs(who, path).into_any()
    } else {
        request_tabs(who, path).into_any()
    };
    let options=list.apps.into_iter().map(|a|view!{<option value=a.id selected=list.query.application_id==Some(a.id)>{format!("{} · {}",a.code,a.name)}</option>}).collect_view();
    let statuses=["pending_division_spv","pending_division_manager","rejected_division_spv","rejected_division_manager","pending_spv","pending_manager","approved","in_progress","resolved","rejected_spv","rejected_manager"].into_iter().map(|s|view!{<option value=s selected=list.query.status==s>{tickets::status_label(s)}</option>}).collect_view();
    let approval_queue = matches!(list.context.as_str(), "spv" | "manager");
    let rows=list.rows.into_iter().map(|t| {
        let pending_division = requests && !who.can_read(SPV) && t.status == "pending_division_spv";
        let approval = (approval_queue || pending_division) && tickets::may_approve(who, &t);
        let dialog = approval.then(|| approval_dialog(who, &t, path));
        let ticket_id = format!("HD-{:06}", t.id);
        let prefix = if is_ts { "/ts-helpdesk/tickets" } else { REQUESTS };
        let href = format!("{prefix}/{}", t.id);
        view!{
        <tr><td>{if approval_queue { ticket_id.into_any() } else { view!{<a href=href.clone() class="text-button">{ticket_id}</a>}.into_any() }}<small class="cell-note">{if history {t.resolved_at.clone()} else {t.created_at}}</small></td>
        <td class="knowledge-title"><strong>{t.title}</strong><small class="cell-note">{if t.kind=="complaint"{"Keluhan"}else{"Permintaan"}}</small></td><td>{t.application}</td>
        <td>{t.requester_name}</td><td><span class="status-tag">{tickets::status_label(&t.status)}</span><small class="cell-note">{if waiting {t.waiting_for.unwrap_or_else(|| "Antrean role approval".into())} else if history {t.resolved_name} else if t.status=="resolved"{format!("{} · {}",t.resolved_name,t.resolved_at)}else if is_ts && t.assigned_name.is_empty(){"Belum ditugaskan".into()}else{t.assigned_name}}</small></td>
        <td>{dialog}{(!approval_queue && !approval).then(||view!{<a href=href class="text-button">"Buka tiket"</a>})}</td></tr>
        }
    }).collect_view();
    let prev = (list.page > 1).then(|| page_url(&list.query, &list.context, list.page - 1));
    let next =
        (list.page * 50 < list.total).then(|| page_url(&list.query, &list.context, list.page + 1));
    view! {
        {tabs}
        <div class=if is_ts {"toolbar ts-intro"} else {"toolbar"}>{if is_ts {view!{<div><span class="section-index">{if history {"Arsip penanganan"}else{"Antrean helpdesk"}}</span><h2>{if waiting {"Menunggu Persetujuan"} else if history {"Riwayat selesai"}else{"Tiket aktif"}}</h2><p>{if waiting {"Lihat tahap dan approver yang sedang ditunggu."} else if history {"Telusuri tiket yang selesai ditangani beserta aplikasi dan petugas penyelesaiannya."}else{"Pantau tiket yang sudah disetujui dan lanjutkan proses penanganannya."}}</p></div>}.into_any()}else{view!{<p><strong>{list.total}</strong>" tiket sesuai filter"</p>}.into_any()}}{(requests&&who.can_edit(REQUESTS)).then(||view!{<a href="/tickets/new" class="button primary">"+ Ajukan tiket"</a>})}</div>
        {metrics}
        {requests.then(||view!{<p class="field-hint">"Pemohon melihat tiket sendiri. SPV, Manajer dan petugas yang berwenang dapat memantau antrean tim."</p>})}
        <section class="panel table-panel"><form action=path method="get" class=if is_ts {"search-form records-filters ticket-filters ts-filters"}else{"search-form records-filters ticket-filters"}>
            <div class="field"><label for="ticket-search">"Cari tiket"</label><input id="ticket-search" type="search" name="q" maxlength="100" value=list.query.q placeholder="Judul, keluhan, pemohon atau aplikasi"/></div>
            <div class="field"><label for="ticket-app-filter">"Filter aplikasi"</label><select id="ticket-app-filter" name="application_id"><option value="0">"Semua aplikasi"</option>{options}</select></div>
            {requests.then(||view!{<div class="field"><label for="ticket-status-filter">"Filter status"</label><select id="ticket-status-filter" name="status"><option value="">"Semua status"</option>{statuses}</select></div>})}
            {is_ts.then(||view!{<div class="field"><label for="ticket-date-from">"Dari tanggal"</label><input id="ticket-date-from" name="date_from" type="date" value=list.query.date_from/></div><div class="field"><label for="ticket-date-to">"Sampai tanggal"</label><input id="ticket-date-to" name="date_to" type="date" value=list.query.date_to/></div>})}
            <div class="filter-actions"><button type="submit" class="button secondary">"Terapkan filter"</button><a href=path class="text-button">"Reset"</a></div>
            {is_ts.then(||view!{<p class="ts-filter-note">{if history {"Periode berdasarkan waktu penyelesaian tiket, UTC+7."}else{"Periode berdasarkan waktu pengajuan tiket, UTC+7."}}</p>})}
        </form><p class="mobile-table-hint">"Geser tabel untuk melihat seluruh kolom."</p>
        <div class="table-scroll" role="region" aria-label="Daftar tiket" tabindex="0"><table class=if is_ts {"records-table ts-table"}else{"records-table"}><thead><tr><th scope="col">{if history {"Nomor / selesai"}else{"Nomor / dibuat"}}</th><th scope="col">"Judul / jenis"</th><th scope="col">"Aplikasi"</th><th scope="col">"Pemohon"</th><th scope="col">{if waiting {"Menunggu persetujuan"} else {"Status / petugas"}}</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{rows}</tbody></table></div>
        {empty.then(||view!{<div class="empty-state"><h2>"Belum ada tiket pada antrean ini"</h2><p>"Tiket akan muncul sesuai tahap approval atau status penanganannya."</p></div>})}
        <nav class="records-pagination" aria-label="Halaman tiket"><p>{format!("Halaman {} · waktu UTC+7",list.page)}</p><div class="row-actions">{prev.map(|u|view!{<a href=u class="button secondary">"Sebelumnya"</a>})}{next.map(|u|view!{<a href=u class="button secondary">"Berikutnya"</a>})}</div></nav></section>
    }
}
pub fn form(who: &Identity, apps: Vec<Application>) -> impl IntoView {
    let empty = apps.is_empty();
    let options = apps
        .into_iter()
        .map(|a| view! {<option value=a.id>{format!("{} · {}",a.code,a.name)}</option>})
        .collect_view();
    view! {
        <a href="/tickets" class="back-link">"Kembali ke Pengajuan Tiket"</a>
        {empty.then(||view!{<div class="notice" role="status">"Belum ada aplikasi aktif. Hubungi administrator untuk menambahkan aplikasi."</div>})}
        <form action="/tickets/save" method="post" data-popup-validation class="panel editor-form ts-editor">{csrf(&who.csrf)}
            <span class="section-index">"01 / Pengajuan Helpdesk"</span><h2>"Permintaan atau keluhan"</h2>
            <div class="field"><label for="ticket-application">"Aplikasi"</label><select id="ticket-application" name="application_id" required disabled=empty><option value="" disabled selected>"Pilih aplikasi"</option>{options}</select></div>
            <div class="field"><label for="ticket-kind">"Jenis pengajuan"</label><select id="ticket-kind" name="kind" required disabled=empty><option value="request">"Permintaan"</option><option value="complaint">"Keluhan"</option></select></div>
            <div class="field"><label for="ticket-title">"Judul tiket"</label><input id="ticket-title" name="title" maxlength="200" required disabled=empty/></div>
            <div class="field"><label for="ticket-description">"Rincian permintaan atau keluhan"</label><textarea id="ticket-description" name="description" rows="8" maxlength="10000" required disabled=empty></textarea></div>
            <p class="field-hint">"Tiket dari luar IT masuk ke SPV divisi, lalu ke Manajer divisi jika ditetapkan. Setelah itu, tiket masuk ke SPV dan Manajer IT."</p>
            <div class="form-actions"><a href="/tickets" class="button secondary">"Batal"</a><button type="submit" class="button primary" disabled=empty>"Ajukan tiket"</button></div>
        </form>
    }
}
pub fn detail(who: &Identity, detail: TicketDetail) -> impl IntoView {
    let technical = detail.technical;
    let t = detail.ticket;
    let back = if technical {
        Some(match t.status.as_str() {
            "resolved" => (
                "/ts-helpdesk/history",
                "/ts-helpdesk",
                "Kembali ke Riwayat selesai",
            ),
            status
                if tickets::approval_stage(status).is_some() && tickets::can_see_waiting(who) =>
            {
                (WAITING, "/ts-helpdesk", "Kembali ke Menunggu Persetujuan")
            }
            "approved" | "in_progress" => (
                "/ts-helpdesk/tickets",
                "/ts-helpdesk",
                "Kembali ke Tiket aktif",
            ),
            _ => ("/ts-helpdesk", "/ts-helpdesk", "Kembali ke TS Helpdesk"),
        })
    } else {
        [
            (REQUESTS, REQUESTS, "Kembali ke Pengajuan Tiket"),
            (SPV, SPV, "Kembali ke Approval SPV"),
            (MANAGER, MANAGER, "Kembali ke Approval Manajer"),
            ("/ts-helpdesk", "/ts-helpdesk", "Kembali ke TS Helpdesk"),
        ]
        .into_iter()
        .find(|(_, permission, _)| who.can_read(permission))
    };
    let own = t.requester_id == Some(who.user.id);
    let stage = tickets::approval_stage(&t.status);
    let same_approver = t.status == "pending_manager" && t.spv_approved_by == Some(who.user.id);
    let decision_dialog =
        (!technical && tickets::may_approve(who, &t)).then(|| approval_dialog(who, &t, ""));
    let can_start = technical && who.can_edit("/ts-helpdesk") && t.status == "approved";
    let can_resolve = technical
        && who.can_edit("/ts-helpdesk")
        && t.status == "in_progress"
        && (t.assigned_to == Some(who.user.id) || who.user.role_id == 1);
    let events = detail.events.into_iter().map(|event| {
        let status = tickets::status_label(&event.status);
        let approved_by = event.from_status.as_deref().and_then(|from| {
            let (stage, label) = tickets::approval_stage(from)?;
            tickets::approval_transition(
                from, stage, "approve", event.status == "pending_division_manager",
            ).filter(|next| *next == event.status).map(|_| label)
        });
        view! {
            <li>
                {if let Some(stage) = approved_by {
                    view! {
                        <strong class="ticket-event-approved"><span aria-hidden="true">"✓"</span>" Disetujui oleh "{stage}</strong>
                        <small class="cell-note">{status}</small>
                    }.into_any()
                } else {
                    view! { <strong>{status}</strong> }.into_any()
                }}
                <small class="cell-note">{event.actor}" · "{event.created_at}" (UTC+7)"</small>
                {(!event.note.is_empty()).then(|| view! { <p class="record-text">{event.note}</p> })}
            </li>
        }
    }).collect_view();
    view! {
        {back.map(|(path, _, label)| view! { <a class="back-link" href=path>{label}</a> })}
        <section class="panel record-summary">
            <div class="ticket-detail-heading">
                <div><span class="section-index">{if t.kind=="complaint"{"Keluhan"}else{"Permintaan"}}</span><h2 class="ticket-title">{t.title}</h2></div>
                <div class="row-actions"><span class="status-tag">{tickets::status_label(&t.status)}</span>{decision_dialog}</div>
            </div>
            <dl>
            <div><dt>"Aplikasi"</dt><dd>{t.application}</dd></div><div><dt>"Pemohon"</dt><dd>{t.requester_name}</dd></div>
            <div><dt>"Waktu dibuat"</dt><dd>{t.created_at}" (UTC+7)"</dd></div><div><dt>"Terakhir diperbarui"</dt><dd>{t.updated_at}" (UTC+7)"</dd></div>
            <div><dt>"Ditangani oleh"</dt><dd>{if t.assigned_name.is_empty(){"Belum ditugaskan".into()}else{t.assigned_name}}</dd></div>
        </dl></section>
        <section class="panel record-note knowledge-article"><h2>"Riwayat aktivitas"</h2><ol class="ticket-timeline">{events}</ol></section>
        <details class="panel record-note knowledge-article">
            <summary>"Rincian pengajuan"</summary><p class="record-text">{t.description}</p>
        </details>
        {(!technical && stage.is_some()&&(own||same_approver)).then(||view!{<p class="notice knowledge-article" role="status">{if own{"Approval harus dilakukan oleh pengguna lain, bukan pemohon tiket."}else{"Approval Manajer harus dilakukan pengguna yang berbeda dari approver SPV."}}</p>})}
        {can_start.then(||view!{<form class="panel editor-form ts-editor knowledge-article" action="/tickets/work" method="post" data-popup-validation>{csrf(&who.csrf)}<input name="id" type="hidden" value=t.id/><input name="action" type="hidden" value="start"/><h2>"Mulai penanganan"</h2><p>"Tiket sudah disetujui SPV dan Manajer IT. Ambil tiket untuk mulai menangani."</p><div class="form-actions"><button class="button primary" type="submit">"Ambil penanganan"</button></div></form>})}
        {can_resolve.then(||view!{<form class="panel editor-form ts-editor knowledge-article" action="/tickets/work" method="post" data-popup-validation>{csrf(&who.csrf)}<input name="id" type="hidden" value=t.id/><input name="action" type="hidden" value="resolve"/><h2>"Selesaikan tiket"</h2><div class="field"><label for="ticket-resolution">"Troubleshooting dan hasil penyelesaian"</label><textarea id="ticket-resolution" name="note" rows="8" required maxlength="20000"></textarea></div><p class="field-hint">"Penyelesaian akan masuk Riwayat selesai dan dapat dibaca pemohon. Catatan yang sudah selesai tidak diubah melalui form ini."</p><div class="form-actions"><button class="button primary" type="submit">"Selesaikan tiket"</button></div></form>})}
        {(t.status=="resolved").then(||view!{<section class="panel record-note knowledge-article"><h2>"Hasil penyelesaian"</h2><p class="field-hint">{t.resolved_name}" · "{t.resolved_at}" (UTC+7)"</p><p class="record-text">{t.resolution}</p>{(technical).then(||t.ts_note_id.map(|id|view!{<a class="button secondary" href=format!("/ts-helpdesk/{id}")>"Lihat Catatan TS"</a>}))}</section>})}
    }
}
