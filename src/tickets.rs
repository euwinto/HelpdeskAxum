use crate::{
    db::AppState,
    handlers::{AppError, csrf, html, require, text, work},
    models::*,
    records,
    views::Page,
};
use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use postgres::{GenericClient, Row};

pub const REQUESTS: &str = "/tickets";
pub const WAITING: &str = "/ts-helpdesk/waiting";
pub const TS: &str = "/ts-helpdesk";
pub const SPV: &str = "/approvals/spv";
pub const MANAGER: &str = "/approvals/manager";
const SELECT:&str="SELECT t.id,t.application_id,a.code || ' · ' || a.name,t.kind,t.title,t.description,t.status,t.requester_id,t.requester_name,t.spv_approved_by,t.assigned_to,t.assigned_name,t.resolution,t.resolved_name,
 to_char(t.created_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS'),
 to_char(t.updated_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS'),
 COALESCE(to_char(t.resolved_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS'),'')
, t.division_supervisor_id,t.division_manager_id,t.it_supervisor_id,t.it_manager_id,approver.name,ts_note.id
 FROM tickets t JOIN applications a ON a.id=t.application_id
 LEFT JOIN users approver ON approver.id=CASE t.status
    WHEN 'pending_division_spv' THEN t.division_supervisor_id
    WHEN 'pending_division_manager' THEN t.division_manager_id
    WHEN 'pending_spv' THEN t.it_supervisor_id
    WHEN 'pending_manager' THEN t.it_manager_id
 END LEFT JOIN ts_helpdesk ts_note ON ts_note.ticket_id=t.id";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(REQUESTS, get(requests))
        .route(WAITING, get(waiting))
        .route("/ts-helpdesk/tickets/{id}", get(technical_detail))
        .route("/tickets/new", get(new))
        .route("/tickets/save", post(create))
        .route("/tickets/{id}", get(detail))
        .route("/tickets/decision", post(decide))
        .route("/tickets/work", post(handle))
        .route(SPV, get(spv))
        .route(MANAGER, get(manager))
        .route("/ts-helpdesk/tickets", get(active))
        .route("/ts-helpdesk/history", get(history))
}
pub fn status_label(status: &str) -> &'static str {
    match status {
        "pending_division_spv" => "Menunggu SPV Divisi",
        "pending_division_manager" => "Menunggu Manajer Divisi",
        "rejected_division_spv" => "Ditolak SPV Divisi",
        "rejected_division_manager" => "Ditolak Manajer Divisi",
        "pending_spv" => "Menunggu SPV IT",
        "pending_manager" => "Menunggu Manajer IT",
        "approved" => "Siap ditangani",
        "in_progress" => "Dalam penanganan",
        "resolved" => "Selesai",
        "rejected_spv" => "Ditolak SPV IT",
        "rejected_manager" => "Ditolak Manajer IT",
        _ => "Status tidak dikenal",
    }
}
fn row(r: &Row) -> Ticket {
    Ticket {
        approval_users: [r.get(17), r.get(18), r.get(19), r.get(20)],
        waiting_for: r.get(21),
        ts_note_id: r.get(22),
        id: r.get(0),
        application_id: r.get(1),
        application: r.get(2),
        kind: r.get(3),
        title: r.get(4),
        description: r.get(5),
        status: r.get(6),
        requester_id: r.get(7),
        requester_name: r.get(8),
        spv_approved_by: r.get(9),
        assigned_to: r.get(10),
        assigned_name: r.get(11),
        resolution: r.get(12),
        resolved_name: r.get(13),
        created_at: r.get(14),
        updated_at: r.get(15),
        resolved_at: r.get(16),
    }
}
pub fn installed(db: &mut impl GenericClient) -> Result<bool, postgres::Error> {
    Ok(db
        .query_one("SELECT to_regclass('tickets') IS NOT NULL", &[])?
        .get(0))
}
fn staff(who: &Identity) -> bool {
    who.user.role_id == 1
        || who.can_edit("/ts-helpdesk")
        || who.can_read(SPV)
        || legacy_manager_access(who)
}
fn legacy_manager_access(who: &Identity) -> bool {
    who.can_read(MANAGER)
        && (who.user.role_id == 1
            || (who.user.division_code.as_deref() == Some("IT")
                && who.user.job_code.as_deref() == Some("MGR"))
            || (who.user.division_id.is_none() && who.user.role_name == "Manajer"))
}
fn find(db: &mut impl GenericClient, id: i64, lock: bool) -> Result<Ticket, AppError> {
    db.query_opt(
        &format!(
            "{SELECT} WHERE t.id=$1 {}",
            if lock { "FOR UPDATE OF t" } else { "" }
        ),
        &[&id],
    )?
    .as_ref()
    .map(row)
    .ok_or_else(AppError::missing)
}
fn visible(who: &Identity, t: &Ticket) -> Result<(), AppError> {
    if staff(who)
        || t.requester_id == Some(who.user.id)
        || t.approval_users.contains(&Some(who.user.id))
    {
        Ok(())
    } else {
        Err(AppError::missing())
    }
}
fn note(value: &str, max: usize, required: bool) -> Result<String, AppError> {
    let value = value.replace("\r\n", "\n");
    let value = value.trim();
    if (required && value.is_empty())
        || value.chars().count() > max
        || value
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(AppError::invalid(
            "Isi catatan tidak valid atau terlalu panjang. Alasan penolakan dan penyelesaian wajib diisi.",
        ));
    }
    Ok(value.into())
}
fn event(
    db: &mut impl GenericClient,
    id: i64,
    who: &Identity,
    from: Option<&str>,
    to: &str,
    note: &str,
) -> Result<(), postgres::Error> {
    db.execute("INSERT INTO ticket_events(ticket_id,actor_id,actor_name,from_status,to_status,note) VALUES($1,$2,$3,$4,$5,$6)",&[&id,&who.user.id,&who.user.name,&from,&to,&note])?;
    Ok(())
}
fn changed(id: i64) -> Response {
    Redirect::to(&format!("/tickets/{id}")).into_response()
}

async fn requests(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "requests").await
}
pub fn can_see_waiting(who: &Identity) -> bool {
    who.can_edit(TS)
}
async fn waiting(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "waiting").await
}
async fn spv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "spv").await
}
async fn manager(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "manager").await
}
async fn active(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "active").await
}
async fn history(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<TicketQuery>,
) -> Result<Response, AppError> {
    list(state, headers, q, "history").await
}
async fn list(
    state: AppState,
    headers: HeaderMap,
    mut q: TicketQuery,
    context: &'static str,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let path=match context{"spv"=>SPV,"manager"=>MANAGER,"active"|"history"|"waiting"=>TS,_=>REQUESTS};
        let who=require(db,&headers,path,false)?;
        let is_waiting = context == "waiting";
        if is_waiting && !can_see_waiting(&who) {
            return Err(AppError(StatusCode::FORBIDDEN, "Antrean persetujuan tersedia untuk petugas penanganan tiket.".into()));
        }
        let own=if staff(&who) || matches!(context,"spv"|"manager") {None}else{Some(who.user.id)};
        q.q=text(&q.q,0,100,"Pencarian")?;
        records::validate_date_range(&q.date_from,&q.date_to)?;
        q.status=match context{"spv"|"manager"|"waiting"=>String::new(),"history"=>"resolved".into(),"active"=>String::new(),_=>q.status};
        if !q.status.is_empty()&&status_label(&q.status)=="Status tidak dikenal"{return Err(AppError::invalid("Filter status tidak valid."));}
        let app=q.application_id.filter(|id|*id>0);
        let date_column=if context=="history"{"t.resolved_at"}else{"t.created_at"};
        let filter=format!(" WHERE ($1::bigint IS NULL OR t.requester_id=$1 OR $1 IN (t.division_supervisor_id,t.division_manager_id)) AND
          (NOT $9::boolean OR (
              (t.status='pending_division_spv' AND t.division_supervisor_id=$8 AND $13::boolean)
              OR (t.status='pending_spv' AND (t.it_supervisor_id IS NULL OR t.it_supervisor_id=$8))
          ))
          AND (NOT $10::boolean OR (
              ($11::boolean AND ((t.status='pending_division_manager' AND t.division_manager_id=$8)
                OR (t.status='pending_manager' AND t.it_manager_id=$8)))
              OR ($12::boolean AND t.status='pending_manager' AND t.it_manager_id IS NULL)
          )) AND ($2::bigint IS NULL OR t.application_id=$2)
          AND ($3='' OR t.status=$3) AND ($4='' OR strpos(lower(t.title || ' ' || t.description || ' ' || t.requester_name || ' ' || a.code || ' ' || a.name),lower($4))>0)
          AND (NOT $5::boolean OR t.status IN ('approved','in_progress'))
          AND (NOT $14::boolean OR t.status IN ('pending_division_spv','pending_division_manager','pending_spv','pending_manager'))
          AND (NULLIF($6::text,'') IS NULL OR {date_column} >= (NULLIF($6,'')::date::timestamp AT TIME ZONE 'Asia/Bangkok'))
          AND (NULLIF($7::text,'') IS NULL OR {date_column} < ((NULLIF($7,'')::date+1)::timestamp AT TIME ZONE 'Asia/Bangkok'))");
        let is_active=context=="active";
        let is_manager=who.user.job_code.as_deref()==Some("MGR");
        let legacy_manager=legacy_manager_access(&who);
        let counts=db.query_one(&format!("SELECT count(*),count(*) FILTER (WHERE t.status='approved'),count(*) FILTER (WHERE t.status='in_progress'),count(DISTINCT t.application_id),count(*) FILTER (WHERE t.resolved_by=$8) FROM tickets t JOIN applications a ON a.id=t.application_id {filter}"),&[&own,&app,&q.status,&q.q,&is_active,&q.date_from,&q.date_to,&who.user.id,&(context=="spv"),&(context=="manager"),&is_manager,&legacy_manager,&who.can_read(REQUESTS),&is_waiting])?;
        let total:i64=counts.get(0);
        let summary=TicketSummary{ready:counts.get(1),working:counts.get(2),applications:counts.get(3),resolved_by_me:counts.get(4)};
        let page=q.page.unwrap_or(1).clamp(1,((total+49)/50).max(1));
        let order=if context=="history"{"t.resolved_at"}else{"t.created_at"};
        let rows=db.query(&format!("{SELECT} {filter} ORDER BY {order} DESC,t.id DESC LIMIT 50 OFFSET $15"),&[&own,&app,&q.status,&q.q,&is_active,&q.date_from,&q.date_to,&who.user.id,&(context=="spv"),&(context=="manager"),&is_manager,&legacy_manager,&who.can_read(REQUESTS),&is_waiting,&((page-1)*50)])?.iter().map(row).collect();
        let apps=records::applications(db)?;
        let notice = q.notice.take().filter(|notice| notice == "saved");
        Ok(html(who,path,Page::TicketList(TicketList{rows,apps,query:q,total,summary,page,context:context.into()}),notice))
    }).await
}
async fn new(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, REQUESTS, true)?;
        let apps = records::applications(db)?
            .into_iter()
            .filter(|a| a.active)
            .collect();
        Ok(html(who, REQUESTS, Page::TicketForm(apps), None))
    })
    .await
}
async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TicketForm>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,REQUESTS,true)?;csrf(&who,&form.csrf)?;
        if !matches!(form.kind.as_str(),"request"|"complaint"){return Err(AppError::invalid("Jenis pengajuan tidak valid."));}
        let title=text(&form.title,1,200,"Judul tiket")?;let description=note(&form.description,10000,true)?;
        let active=db.query_opt("SELECT active FROM applications WHERE id=$1 FOR SHARE",&[&form.application_id])?.is_some_and(|r|r.get::<_,bool>(0));
        if !active{return Err(AppError::invalid("Pilih aplikasi aktif yang tersedia."));}
        let division = who.user.division_id.ok_or_else(|| AppError::invalid("Divisi akun belum ditetapkan. Hubungi administrator."))?;
        let (division_supervisor, division_manager, it_supervisor, it_manager) = approval_users(db, division, who.user.id)?;
        let status = if division_supervisor.is_some() { "pending_division_spv" } else { "pending_spv" };
        let id:i64=db.query_one("INSERT INTO tickets(application_id,kind,title,description,requester_id,requester_name,status,division_id,division_supervisor_id,division_manager_id,it_supervisor_id,it_manager_id)
            VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12) RETURNING id",&[&form.application_id,&form.kind,&title,&description,&who.user.id,&who.user.name,&status,&division,&division_supervisor,&division_manager,&it_supervisor,&it_manager])?.get(0);
        event(db,id,&who,None,status,"Pengajuan dibuat.")?;Ok(changed(id))
    }).await
}
async fn detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    ticket_detail(state, headers, id, false).await
}

async fn technical_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    ticket_detail(state, headers, id, true).await
}

async fn ticket_detail(
    state: AppState,
    headers: HeaderMap,
    id: i64,
    technical: bool,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=crate::auth::identity(db,&headers)?.ok_or_else(||AppError(StatusCode::UNAUTHORIZED,String::new()))?;
        let can_read_request = [REQUESTS, SPV, MANAGER].into_iter().any(|path| who.can_read(path));
        if (technical && !who.can_read(TS)) || (!technical && !can_read_request && !who.can_read(TS)) {
            return Err(AppError(StatusCode::FORBIDDEN,"Kamu tidak memiliki akses tiket.".into()));
        }
        let ticket=find(db,id,false)?;visible(&who,&ticket)?;
        if !technical && !can_read_request {
            return Ok(Redirect::to(&format!("/ts-helpdesk/tickets/{id}")).into_response());
        }
        let events=db.query("SELECT actor_name,to_status,note,to_char(created_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS'),from_status FROM ticket_events WHERE ticket_id=$1 ORDER BY id",&[&id])?.iter().map(|r|TicketEvent{actor:r.get(0),status:r.get(1),note:r.get(2),created_at:r.get(3),from_status:r.get(4)}).collect();
        let path=if technical {TS} else {REQUESTS};
        Ok(html(who,path,Page::TicketDetail(TicketDetail{technical,ticket,events}),None))
    }).await
}

fn approvers(
    db: &mut impl GenericClient,
    division: i64,
    manager_required: bool,
) -> Result<(i64, Option<i64>), AppError> {
    let row = db
        .query_opt(
            "SELECT s.id,d.manager_id,d.code FROM divisions d
         JOIN users s ON s.id=d.supervisor_id AND s.division_id=d.id AND s.active
         JOIN job_titles sj ON sj.id=s.job_title_id AND sj.code='SPV'
         WHERE d.id=$1 FOR SHARE OF d,s",
            &[&division],
        )?
        .ok_or_else(|| {
            AppError::invalid(if manager_required {
                "Tetapkan SPV IT yang aktif di Master Divisi."
            } else {
                "Tetapkan SPV yang aktif untuk divisi pemohon di Master Divisi."
            })
        })?;
    let supervisor = row.get(0);
    let manager: Option<i64> = row.get(1);
    let code: String = row.get(2);
    if let Some(manager) = manager {
        let valid = db.query_opt(
            "SELECT u.id FROM users u JOIN job_titles j ON j.id=u.job_title_id
             WHERE u.id=$1 AND u.division_id=$2 AND u.active AND j.code='MGR' FOR SHARE OF u",
            &[&manager, &division],
        )?;
        if valid.is_none() {
            return Err(AppError::invalid(&format!(
                "Manajer divisi {code} sudah ditetapkan, tetapi akunnya tidak aktif atau jabatan/divisinya tidak sesuai. Periksa Master Divisi."
            )));
        }
    }
    Ok((supervisor, manager))
}

type ApprovalUsers = (Option<i64>, Option<i64>, i64, i64);

fn approval_users(
    db: &mut impl GenericClient,
    division: i64,
    requester: i64,
) -> Result<ApprovalUsers, AppError> {
    let it: i64 = db
        .query_one("SELECT id FROM divisions WHERE code='IT'", &[])?
        .get(0);
    let (it_spv, it_manager) = approvers(db, it, true)?;
    let it_manager = it_manager
        .ok_or_else(|| AppError::invalid("Tetapkan Manajer IT yang aktif di Master Divisi."))?;
    let (spv, manager) = if division == it {
        (None, None)
    } else {
        let (spv, manager) = approvers(db, division, false)?;
        (Some(spv), manager)
    };
    if [spv, manager, Some(it_spv), Some(it_manager)].contains(&Some(requester)) {
        return Err(AppError::invalid(
            "Pemohon terdaftar sebagai approver pada jalur ini. Hubungi administrator.",
        ));
    }
    for (account, path) in [(it_spv, SPV), (it_manager, MANAGER)] {
        let user = crate::db::user(db, account)?.ok_or_else(AppError::missing)?;
        if !crate::db::permissions(db, user.role_id)?
            .iter()
            .any(|p| p.menu.path == path && p.menu.active && p.edit)
        {
            return Err(AppError::invalid(
                "Role approver IT belum memiliki izin Edit pada menu approval yang sesuai.",
            ));
        }
    }
    for (account, path) in [(spv, REQUESTS), (manager, MANAGER)] {
        let Some(account) = account else { continue };
        let user = crate::db::user(db, account)?.ok_or_else(AppError::missing)?;
        if !crate::db::permissions(db, user.role_id)?.iter().any(|p| {
            p.menu.path == path && p.menu.active && if path == MANAGER { p.edit } else { p.read }
        }) {
            return Err(AppError::invalid(
                "SPV divisi perlu izin Baca Pengajuan Tiket dan Manajer divisi perlu izin Edit Approval Manajer.",
            ));
        }
    }
    Ok((spv, manager, it_spv, it_manager))
}

pub fn approval_stage(status: &str) -> Option<(&'static str, &'static str)> {
    match status {
        "pending_division_spv" => Some(("division_spv", "SPV Divisi")),
        "pending_division_manager" => Some(("division_manager", "Manajer Divisi")),
        "pending_spv" => Some(("spv", "SPV IT")),
        "pending_manager" => Some(("manager", "Manajer IT")),
        _ => None,
    }
}

pub fn may_approve(who: &Identity, ticket: &Ticket) -> bool {
    if ticket.requester_id == Some(who.user.id) {
        return false;
    }
    let assigned = |index: usize| ticket.approval_users[index] == Some(who.user.id);
    let allowed_it = |index: usize, path| {
        who.can_edit(path) && (ticket.approval_users[index].is_none() || assigned(index))
    };
    let manager = who.can_edit(MANAGER) && who.user.job_code.as_deref() == Some("MGR");
    match ticket.status.as_str() {
        "pending_division_spv" => who.can_read(REQUESTS) && assigned(0),
        "pending_division_manager" => manager && assigned(1),
        "pending_spv" => allowed_it(2, SPV),
        "pending_manager" => {
            let eligible = if ticket.approval_users[3].is_some() {
                manager && assigned(3)
            } else {
                who.can_edit(MANAGER) && legacy_manager_access(who)
            };
            eligible && ticket.spv_approved_by != Some(who.user.id)
        }
        _ => false,
    }
}

pub fn approval_transition(
    status: &str,
    stage: &str,
    action: &str,
    has_division_manager: bool,
) -> Option<&'static str> {
    match (status, stage, action) {
        ("pending_division_spv", "division_spv", "approve") => Some(if has_division_manager {
            "pending_division_manager"
        } else {
            "pending_spv"
        }),
        ("pending_division_spv", "division_spv", "reject") => Some("rejected_division_spv"),
        ("pending_division_manager", "division_manager", "approve") => Some("pending_spv"),
        ("pending_division_manager", "division_manager", "reject") => {
            Some("rejected_division_manager")
        }
        ("pending_spv", "spv", "approve") => Some("pending_manager"),
        ("pending_spv", "spv", "reject") => Some("rejected_spv"),
        ("pending_manager", "manager", "approve") => Some("approved"),
        ("pending_manager", "manager", "reject") => Some("rejected_manager"),
        _ => None,
    }
}
async fn decide(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TicketAction>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = crate::auth::identity(db, &headers)?
            .ok_or_else(|| AppError(StatusCode::UNAUTHORIZED, String::new()))?;
        csrf(&who, &form.csrf)?;
        let ticket = find(db, form.id, true)?;
        visible(&who, &ticket)?;
        let (stage, _) = approval_stage(&ticket.status).ok_or_else(|| {
            AppError::invalid("Tiket ini tidak lagi menunggu approval. Muat ulang halaman.")
        })?;
        if !may_approve(&who, &ticket) {
            return Err(AppError(
                StatusCode::FORBIDDEN,
                "Tiket menunggu approver pada tahap yang berbeda.".into(),
            ));
        }
        if ticket.requester_id == Some(who.user.id) {
            return Err(AppError::invalid(
                "Pemohon tidak dapat menyetujui atau menolak tiketnya sendiri.",
            ));
        }
        if stage == "manager" && ticket.spv_approved_by == Some(who.user.id) {
            return Err(AppError::invalid(
                "Approval Manajer IT harus dilakukan pengguna yang berbeda dari approver SPV.",
            ));
        }
        let next = approval_transition(
            &ticket.status,
            stage,
            &form.action,
            ticket.approval_users[1].is_some(),
        )
        .ok_or_else(|| AppError::invalid("Keputusan approval tidak valid."))?;
        let reason = note(&form.note, 2000, form.action == "reject")?;
        if next == "pending_manager" {
            db.execute(
                "UPDATE tickets SET status=$1,spv_approved_by=$2,updated_at=now() WHERE id=$3",
                &[&next, &who.user.id, &form.id],
            )?;
        } else if next == "approved" {
            db.execute(
                "UPDATE tickets SET status=$1,manager_approved_by=$2,updated_at=now() WHERE id=$3",
                &[&next, &who.user.id, &form.id],
            )?;
        } else {
            db.execute(
                "UPDATE tickets SET status=$1,updated_at=now() WHERE id=$2",
                &[&next, &form.id],
            )?;
        }
        event(db, form.id, &who, Some(&ticket.status), next, &reason)?;
        let queue = match (stage, form.return_to.as_deref()) {
            ("division_spv" | "spv", Some(SPV)) if who.can_read(SPV) => Some(SPV),
            ("division_manager" | "manager", Some(MANAGER)) if who.can_read(MANAGER) => {
                Some(MANAGER)
            }
            ("division_spv", Some(REQUESTS)) if who.can_read(REQUESTS) => Some(REQUESTS),
            _ => None,
        };
        Ok(queue.map_or_else(|| changed(form.id), |path| crate::handlers::saved(path)))
    })
    .await
}
async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TicketAction>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,"/ts-helpdesk",true)?;csrf(&who,&form.csrf)?;
        let ticket=find(db,form.id,true)?;
        if form.action=="start"&&ticket.status=="approved"{
            db.execute("UPDATE tickets SET status='in_progress',assigned_to=$1,assigned_name=$2,updated_at=now() WHERE id=$3",&[&who.user.id,&who.user.name,&form.id])?;
            event(db,form.id,&who,Some(&ticket.status),"in_progress","Penanganan dimulai.")?;
        }else if form.action=="resolve"&&ticket.status=="in_progress"&&(ticket.assigned_to==Some(who.user.id)||who.user.role_id==1){
            let resolution=note(&form.note,20000,true)?;
            db.execute("UPDATE tickets SET status='resolved',resolution=$1,resolved_by=$2,resolved_name=$3,resolved_at=now(),updated_at=now() WHERE id=$4",&[&resolution,&who.user.id,&who.user.name,&form.id])?;
            db.execute("INSERT INTO ts_helpdesk(ticket_id,application_id,trouble,troubleshooting,created_by,updated_by)
                VALUES($1,$2,$3,$4,$5,$5) ON CONFLICT (ticket_id) DO NOTHING",
                &[&form.id,&ticket.application_id,&ticket.title,&resolution,&who.user.id])?;
            event(db,form.id,&who,Some(&ticket.status),"resolved",&resolution)?;
        }else{return Err(AppError::invalid("Status tiket atau penanggung jawab tidak sesuai. Muat ulang halaman."));}
        Ok(Redirect::to(&format!("/ts-helpdesk/tickets/{}",form.id)).into_response())
    }).await
}
pub fn apply_division_schema(db: &mut impl GenericClient) -> Result<(), postgres::Error> {
    if !db
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version=14)",
            &[],
        )?
        .get::<_, bool>(0)
    {
        db.batch_execute(include_str!("../migrations/014_division_approval.sql"))?;
    }
    if !db
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version=15)",
            &[],
        )?
        .get::<_, bool>(0)
    {
        db.batch_execute(include_str!("../migrations/015_manager_approval_queue.sql"))?;
    }
    if !db
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version=17)",
            &[],
        )?
        .get::<_, bool>(0)
    {
        db.batch_execute(include_str!("../migrations/017_ticket_ts_notes.sql"))?;
    }
    Ok(())
}

pub fn apply_schema(
    pool: &crate::config::Pool,
    schema: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut c = pool.get()?;
    let mut tx = c.transaction()?;
    tx.batch_execute(&format!("SET LOCAL search_path TO \"{schema}\",pg_catalog"))?;
    tx.batch_execute(include_str!("../migrations/006_ticket_workflow.sql"))?;
    apply_division_schema(&mut tx)?;
    tx.commit()?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approvals_cannot_skip_or_repeat_stages() {
        assert_eq!(
            approval_transition("pending_division_spv", "division_spv", "approve", false),
            Some("pending_spv")
        );
        assert_eq!(
            approval_transition("pending_division_spv", "spv", "approve", false),
            None
        );
        assert_eq!(
            approval_transition("pending_division_spv", "division_spv", "approve", true),
            Some("pending_division_manager")
        );
        assert_eq!(
            approval_transition(
                "pending_division_manager",
                "division_manager",
                "approve",
                true
            ),
            Some("pending_spv")
        );
        assert_eq!(
            approval_transition("pending_division_spv", "spv", "approve", true),
            None
        );
        assert_eq!(
            approval_transition(
                "pending_division_manager",
                "division_manager",
                "reject",
                true
            ),
            Some("rejected_division_manager")
        );
        assert_eq!(
            approval_transition("pending_spv", "spv", "approve", true),
            Some("pending_manager")
        );
        assert_eq!(
            approval_transition("pending_manager", "manager", "approve", true),
            Some("approved")
        );
        assert_eq!(
            approval_transition("pending_spv", "manager", "approve", true),
            None
        );
        assert_eq!(
            approval_transition("pending_manager", "spv", "approve", true),
            None
        );
        assert_eq!(
            approval_transition("resolved", "manager", "approve", true),
            None
        );
        assert_eq!(
            approval_transition("pending_spv", "spv", "reject", true),
            Some("rejected_spv")
        );
        assert_eq!(
            approval_transition("pending_manager", "manager", "reject", true),
            Some("rejected_manager")
        );
        assert!(note("\n ", 2000, true).is_err());
        assert!(note("\0", 100, false).is_err());
    }
}
