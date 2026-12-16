use crate::models::*;
use leptos::prelude::*;

pub enum Page {
    Dashboard(Option<(i64, i64, i64)>),
    Users(Vec<User>, String),
    UserForm(Option<User>, Vec<Role>, crate::organization::Options),
    Organization(crate::organization::MasterPage),
    Roles(Vec<Role>),
    RoleForm(Option<Role>),
    Permissions(Role, Vec<Permission>),
    Menus(Vec<Menu>),
    MenuForm(Option<Menu>),
    Profile(bool),
    Applications(Vec<Application>, Vec<KnowledgeMenu>, String),
    ApplicationForm(Option<Application>),
    Troubles(TroubleList),
    TroubleForm(Option<Trouble>, Vec<Application>),
    TroubleDetail(Trouble),
    KnowledgeList(KnowledgeList),
    KnowledgeForm(Option<Knowledge>, Vec<Application>, Vec<KnowledgeMenu>),
    KnowledgeDetail(Knowledge),
    TicketList(TicketList),
    TicketForm(Vec<Application>),
    TicketDetail(TicketDetail),
    Workspace(String),
}

impl Page {
    fn title(&self) -> String {
        match self {
            Self::Dashboard(_) => "Ringkasan workspace".into(),
            Self::Users(..) => "Master User".into(),
            Self::UserForm(user, ..) => if user.is_some() {
                "Edit user"
            } else {
                "Tambah user"
            }
            .into(),
            Self::Organization(page) => page.title().into(),
            Self::Roles(..) => "Master Role".into(),
            Self::RoleForm(role) => if role.is_some() {
                "Edit role"
            } else {
                "Tambah role"
            }
            .into(),
            Self::Permissions(role, ..) => format!("Hak akses: {}", role.name),
            Self::Menus(_) => "Master Menu".into(),
            Self::MenuForm(menu) => if menu.is_some() {
                "Edit menu"
            } else {
                "Tambah menu"
            }
            .into(),
            Self::Profile(_) => "Profil & akses saya".into(),
            Self::Applications(..) => "Master Aplikasi".into(),
            Self::ApplicationForm(app) => if app.is_some() {
                "Edit aplikasi"
            } else {
                "Tambah aplikasi"
            }
            .into(),
            Self::Troubles(_) => "TS Helpdesk".into(),
            Self::TroubleForm(record, _) => if record.is_some() {
                "Edit catatan TS"
            } else {
                "Tambah catatan TS"
            }
            .into(),
            Self::TroubleDetail(record) => format!("Catatan TS #{}", record.id),
            Self::KnowledgeList(_) => "Knowledge".into(),
            Self::KnowledgeForm(row, _, _) => if row.is_some() {
                "Edit knowledge"
            } else {
                "Tambah knowledge"
            }
            .into(),
            Self::KnowledgeDetail(row) => row.title.clone(),
            Self::TicketList(list) => match list.context.as_str() {
                "spv" => "Approval SPV",
                "manager" => "Approval Manajer",
                "waiting" => "TS Helpdesk",
                "active" => "TS Helpdesk",
                "history" => "TS Helpdesk",
                _ => "Pengajuan Tiket",
            }
            .into(),
            Self::TicketForm(_) => "Ajukan tiket".into(),
            Self::TicketDetail(detail) if detail.technical => {
                format!("Penanganan HD-{:06}", detail.ticket.id)
            }
            Self::TicketDetail(detail) => format!("Tiket HD-{:06}", detail.ticket.id),
            Self::Workspace(name) => name.clone(),
        }
    }
    fn description(&self) -> &'static str {
        match self {
            Self::Dashboard(_) => {
                "Siapkan pengguna dan hak akses untuk workspace IT helpdesk kamu."
            }
            Self::Users(..) => "Kelola akun, role, dan status pengguna dalam satu tempat.",
            Self::UserForm(..) => {
                "Tentukan identitas pengguna dan role yang sesuai dengan tugasnya."
            }
            Self::Organization(_) => "",
            Self::Roles(..) => "Susun tanggung jawab tim melalui role dan izin per menu.",
            Self::RoleForm(_) => {
                "Beri nama role berdasarkan tanggung jawab, lalu tentukan hak aksesnya."
            }
            Self::Permissions(..) => {
                "Tentukan menu yang terlihat, data yang boleh dibaca, dan tindakan yang boleh dilakukan."
            }
            Self::Menus(_) => "Atur nama, grup, urutan, dan ketersediaan menu navigasi.",
            Self::MenuForm(_) => {
                "Rapikan navigasi agar tim mudah menemukan halaman yang dibutuhkan."
            }
            Self::Profile(_) => "Lihat hak akses akun dan pengaturan login kamu.",
            Self::Applications(..) => {
                "Kelola kode dan nama aplikasi yang digunakan dalam pencatatan TS Helpdesk."
            }
            Self::ApplicationForm(_) => {
                "Tentukan kode unik dan nama aplikasi agar mudah dipilih saat mencatat trouble."
            }
            Self::Troubles(_) => {
                "Catat trouble dan troubleshooting berdasarkan aplikasi agar penanganannya mudah ditemukan kembali."
            }
            Self::TroubleForm(..) => {
                "Pilih aplikasi, jelaskan trouble, lalu catat troubleshooting yang sudah dilakukan."
            }
            Self::TroubleDetail(_) => {
                "Rincian trouble dan troubleshooting yang dicatat oleh tim helpdesk."
            }
            Self::Workspace(_) => "Ruang untuk modul helpdesk kamu.",
            Self::KnowledgeList(_) => "Temukan panduan dan pengetahuan berdasarkan aplikasi.",
            Self::KnowledgeForm(..) => "Pilih aplikasi, isi judul, lalu tulis panduan untuk tim.",
            Self::KnowledgeDetail(_) => "Panduan dan pengetahuan yang disimpan oleh tim helpdesk.",
            Self::TicketList(list) if list.context == "waiting" => {
                "Lihat tahap persetujuan dan approver yang sedang ditunggu."
            }
            Self::TicketList(_) => {
                "Pantau pengajuan, persetujuan, penanganan, dan riwayat tiket Helpdesk."
            }
            Self::TicketForm(_) => {
                "Sampaikan permintaan atau keluhan untuk ditinjau SPV dan Manajer IT."
            }
            Self::TicketDetail(detail) if detail.technical => {
                "Rincian kendala, persetujuan, dan hasil penanganan Helpdesk."
            }
            Self::TicketDetail(_) => {
                "Rincian pengajuan dan jejak persetujuan serta penanganan tiket."
            }
        }
    }
}

fn render(view: impl IntoView) -> String {
    view.into_view().to_html()
}

pub(crate) fn csrf(value: &str) -> impl IntoView + use<> {
    view! { <input type="hidden" name="csrf" value=value.to_owned()/> }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|p| p.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

fn nav_number(path: &str) -> &'static str {
    match path {
        "/" => "01",
        "/users" => "02",
        "/roles" => "03",
        "/menus" => "04",
        "/applications" => "05",
        "/ts-helpdesk" => "06",
        "/knowledge" => "07",
        "/tickets" => "08",
        "/approvals/spv" => "09",
        "/approvals/manager" => "10",
        _ => "+",
    }
}

pub fn document(who: Identity, path: &str, page: Page, notice: Option<String>) -> String {
    Owner::new().with(|| {
        let title = page.title();
        let description = page.description();
        let mut section = String::new();
        let nav = who.permissions.iter().filter(|p|p.menu.active && p.show && p.read).map(|p| {
            let heading = if section!=p.menu.section {
                section = p.menu.section.clone();
                Some(view! {<p class="nav-group">{section.clone()}</p>})
            } else { None };
            let active = p.menu.path==path;
            view! {
                {heading}
                <a class=if active {"nav-link current"} else {"nav-link"} href=p.menu.path.clone() title=p.menu.name.clone() aria-label=p.menu.name.clone() aria-current=active.then_some("page")>
                    <span class="nav-number" aria-hidden="true">{if nav_number(&p.menu.path)=="+" {format!("{:02}",p.menu.id)} else {nav_number(&p.menu.path).to_owned()}}</span>
                    <span class="nav-label">{p.menu.name.clone()}</span>
                    {active.then(||view!{<span class="current-mark" aria-hidden="true">"/"</span>})}
                </a>
            }
        }).collect_view();
        let ticket_validation = matches!(&page, Page::TicketForm(_) | Page::TicketDetail(_) | Page::TicketList(_));
        let content = content(&who,page);
        render(view! {
            <!DOCTYPE html>
            <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{format!("{title} · IT Helpdesk")}</title>
                <link rel="stylesheet" href="/assets/app.css"/>
                {ticket_validation.then(|| view! {
                    <link rel="stylesheet" href="/assets/vendor/sweetalert2/sweetalert2.min.css"/>
                    <script src="/assets/vendor/sweetalert2/sweetalert2.min.js" defer></script>
                })}
                <script src="/assets/app.js" defer></script>
            </head>
            <body>
                <a class="skip-link" href="#main">"Langsung ke konten"</a>
                <div class="app-shell">
                    <aside id="workspace-sidebar" class="sidebar" aria-label="Navigasi workspace">
                        <div class="sidebar-heading"><div class="brand"><span class="brand-name">"IT Helpdesk"</span><span class="brand-short" aria-hidden="true">"IT"</span><span class="brand-caption">"Workspace administrasi"</span></div>
                        <button class="sidebar-toggle" type="button" aria-label="Kecilkan sidebar" title="Kecilkan sidebar" aria-expanded="true" aria-controls="workspace-sidebar" hidden><svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="m14 6-6 6 6 6"/></svg></button></div>
                        <details id="nav-disclosure" open>
                            <summary>"Menu navigasi"</summary>
                            <div class="nav-content">
                                <nav aria-label="Menu utama">{nav}</nav>
                                <div class="sidebar-bottom">
                                    <p>"Role aktif"</p><strong>{who.user.role_name.clone()}</strong>
                                    <a href="/profile" class="sidebar-profile" title="Lihat akses saya" aria-label="Lihat akses saya"><span class="sidebar-profile-label">"Lihat akses saya"</span><span aria-hidden="true">"↗"</span></a>
                                </div>
                            </div>
                        </details>
                    </aside>
                    <div class="workspace">
                        <header class="topbar">
                            <div class="breadcrumb"><span>"Workspace"</span><span aria-hidden="true">"/"</span><strong>{title.clone()}</strong></div>
                            <details class="account-menu">
                                <summary><span class="avatar" aria-hidden="true">{initials(&who.user.name)}</span><span class="account-name">{who.user.name.clone()}</span><span aria-hidden="true">"⌄"</span></summary>
                                <div class="account-popover"><p>{who.user.email.clone()}</p><a href="/profile">"Profil & password"</a><form method="post" action="/logout">{csrf(&who.csrf)}<button type="submit" class="logout">"Keluar dari akun"</button></form></div>
                            </details>
                        </header>
                        <main id="main" tabindex="-1">
                            <div class="page-heading"><div><h1>{title}</h1><p>{description}</p></div></div>
                            {notice.and_then(|n|notice_text(&n)).map(|n|view!{<div class="notice success" role="status">{n}</div>})}
                            <p class="submit-status" role="status" aria-live="polite" hidden>"Sedang memproses. Mohon tunggu…"</p>
                            {content}
                        </main>
                        <footer class="workspace-footer"><span>"IT Helpdesk"</span><span>"Administrasi workspace"</span></footer>
                    </div>
                </div>
            </body>
            </html>
        })
    })
}

fn notice_text(code: &str) -> Option<&'static str> {
    match code {
        "saved" => Some("Perubahan berhasil disimpan."),
        "deleted" => Some("Knowledge berhasil dihapus."),
        "menu_saved" => Some("Menu aplikasi berhasil ditambahkan."),
        "role_created" => Some(
            "Role berhasil dibuat. Pilih hak aksesnya di bawah ini; role baru belum memiliki akses menu.",
        ),
        _ => None,
    }
}

fn content(who: &Identity, page: Page) -> AnyView {
    match page {
        Page::Dashboard(counts)=>dashboard(who,counts).into_any(),
        Page::Users(rows,query)=>users(who,rows,query).into_any(),
        Page::UserForm(user,roles,options)=>user_form(who,user,roles,options).into_any(),
        Page::Organization(page)=>crate::organization::view(who,page).into_any(),
        Page::Roles(roles)=>roles_page(who,roles).into_any(),
        Page::RoleForm(role)=>role_form(who,role).into_any(),
        Page::Permissions(role,permissions)=>permissions_page(who,role,permissions).into_any(),
        Page::Menus(menus)=>menus_page(who,menus).into_any(),
        Page::MenuForm(menu)=>menu_form(who,menu).into_any(),
        Page::Profile(local_password)=>profile(who,local_password).into_any(),
        Page::Applications(rows,menus,query)=>crate::records_views::applications(who,rows,menus,query).into_any(),
        Page::ApplicationForm(row)=>crate::records_views::application_form(who,row).into_any(),
        Page::Troubles(list)=>crate::records_views::troubles(who,list).into_any(),
        Page::TroubleForm(row,apps)=>crate::records_views::trouble_form(who,row,apps).into_any(),
        Page::TroubleDetail(row)=>crate::records_views::trouble_detail(who,row).into_any(),
        Page::KnowledgeList(list)=>crate::knowledge_views::list(who,list).into_any(),
        Page::KnowledgeForm(row,apps,menus)=>crate::knowledge_views::form(who,row,apps,menus).into_any(),
        Page::KnowledgeDetail(row)=>crate::knowledge_views::detail(who,row).into_any(),
        Page::TicketList(list)=>crate::ticket_views::list(who,list).into_any(),
        Page::TicketForm(apps)=>crate::ticket_views::form(who,apps).into_any(),
        Page::TicketDetail(detail)=>crate::ticket_views::detail(who,detail).into_any(),
        Page::Workspace(name)=>view! {
            <section class="panel empty-state"><span class="section-index">"Modul"</span><h2>{name}</h2><p>"Menu sudah tersedia. Konten modul ini belum dibuat."</p><a class="button secondary" href="/profile">"Lihat akses saya"</a></section>
        }.into_any(),
    }
}

fn dashboard(who: &Identity, counts: Option<(i64, i64, i64)>) -> impl IntoView {
    let links = who.permissions.iter().filter(|p|p.menu.active && p.read && p.show && p.menu.path!="/").map(|p|view!{
        <a class="destination" href=p.menu.path.clone()><span class="destination-index" aria-hidden="true">{nav_number(&p.menu.path)}</span><span><strong>{p.menu.name.clone()}</strong><small>{if p.edit {"Baca dan kelola data"} else {"Akses baca"}}</small></span><span class="destination-arrow" aria-hidden="true">"↗"</span></a>
    }).collect_view();
    let allowed = who
        .permissions
        .iter()
        .filter(|p| p.menu.active && p.read)
        .count();
    view! {
        <section class="welcome-panel"><div><span class="section-index">"Workspace kamu"</span><h2>{format!("Selamat datang, {}.",who.user.name)}</h2><p>"Mulai dari pengaturan tim. Pastikan setiap orang mendapatkan akses sesuai tanggung jawabnya."</p></div><div class="welcome-role"><span>"Masuk sebagai"</span><strong>{who.user.role_name.clone()}</strong><a href="/profile">"Periksa hak akses"</a></div></section>
        {counts.map(|(users,roles,menus)|view!{
            <dl class="workspace-numbers"><div><dt>"User aktif"</dt><dd>{users}</dd></div><div><dt>"Role tersedia"</dt><dd>{roles}</dd></div><div><dt>"Menu aktif"</dt><dd>{menus}</dd></div></dl>
        })}
        <div class="dashboard-columns">
            <section class="panel"><div class="panel-heading"><div><span class="section-index">"01 / Navigasi"</span><h2>"Halaman kerja"</h2></div></div><div class="destination-list">{links}</div><p class="panel-footnote">"Daftar ini mengikuti izin menu pada role kamu."</p></section>
            <section class="panel access-explainer"><span class="section-index">"02 / Hak akses"</span><h2>"Akses yang jelas untuk setiap peran."</h2><p>{format!("Role kamu dapat membaca {allowed} menu aktif.")}</p><dl><div><dt>"Tampil"</dt><dd>"Menu terlihat di navigasi."</dd></div><div><dt>"Baca"</dt><dd>"Halaman dan datanya dapat dibuka."</dd></div><div><dt>"Edit"</dt><dd>"Data dapat ditambah, diubah, dan dihapus."</dd></div></dl></section>
        </div>
        <div class="scope-note"><strong>"Fondasi administrasi helpdesk"</strong><p>"Manajemen user, role, dan menu sudah tersedia. Modul tiket belum termasuk pada tahap ini."</p></div>
    }
}

fn toolbar(label: &'static str, href: &'static str, allowed: bool, count: usize) -> impl IntoView {
    view! {<div class="toolbar"><p><strong>{count}</strong>" data ditampilkan"</p>{allowed.then(||view!{<a class="button primary" href=href><span aria-hidden="true">"+"</span>{label}</a>})}</div>}
}

pub(crate) fn status(active: bool) -> impl IntoView {
    view! {<span class=if active {"status active"} else {"status inactive"}>{if active {"Aktif"} else {"Nonaktif"}}</span>}
}

pub(crate) fn delete_form(
    action: &'static str,
    id: i64,
    token: &str,
    label: String,
) -> impl IntoView + use<> {
    view! {
        <form method="post" action=action class="inline-form" data-confirm=label.clone()>
            {csrf(token)}<input type="hidden" name="id" value=id/>
            <button type="submit" class="text-button danger" aria-label=label.clone()>"Hapus"</button>
        </form>
    }
}

fn users(who: &Identity, rows: Vec<User>, query: String) -> impl IntoView {
    let edit = who.can_edit("/users");
    let count = rows.len();
    let empty = rows.is_empty();
    let content = rows.into_iter().map(|user| {
        let editable = edit && (who.user.role_id==1 || user.role_id!=1);
        let own = user.id==who.user.id;
        view!{<tr>
            <td><div class="person-cell"><span class="avatar" aria-hidden="true">{initials(&user.name)}</span><div><strong>{user.name}</strong>{own.then(||view!{<small>"Akun kamu"</small>})}</div></div></td>
            <td>{user.email}</td><td>{user.division}</td><td>{user.job_title}</td><td><span class="role-label">{user.role_name}</span></td><td>{status(user.active)}</td>
            <td><div class="row-actions">{editable.then(||view!{<a class="text-button" href=format!("/users/{}/edit",user.id) aria-label=format!("Edit user {}",user.id)>"Edit"</a>})}
            {(editable && !own).then(||delete_form("/users/delete",user.id,&who.csrf,format!("Hapus user {}?",user.id)))}</div></td>
        </tr>}
    }).collect_view();
    view! {
        {toolbar("Tambah user","/users/new",edit,count)}
        <section class="panel table-panel">
            <form method="get" action="/users" class="search-form"><label for="user-search">"Cari user"</label><div><input id="user-search" name="q" type="search" value=query placeholder="Nama, email, role, divisi, atau jabatan" maxlength="100"/><button class="button secondary" type="submit">"Cari"</button><a href="/users" class="text-button">"Reset"</a></div></form>
            <div class="table-scroll" role="region" aria-label="Daftar user" tabindex="0"><table><thead><tr><th scope="col">"Pengguna"</th><th scope="col">"Email"</th><th scope="col">"Divisi"</th><th scope="col">"Jabatan"</th><th scope="col">"Role"</th><th scope="col">"Status"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{content}</tbody></table></div>
            {empty.then(||view!{<div class="empty-state"><h2>"User tidak ditemukan"</h2><p>"Coba kata pencarian lain atau tambahkan pengguna baru."</p></div>})}
            <p class="panel-footnote">"User nonaktif tidak dapat masuk. Perubahan role berlaku pada permintaan berikutnya."</p>
        </section>
    }
}

fn field(
    label: &'static str,
    name: &'static str,
    value: String,
    kind: &'static str,
    required: bool,
) -> impl IntoView {
    view! {<div class="field"><label for=name>{label}</label><input id=name name=name type=kind value=value required=required maxlength=match (name,kind) { ("division" | "job_title",_)=>100, (_,"password")=>128, _=>254 } autocomplete=match (name,kind) { ("email",_)=>"email", ("current_password",_)=>"current-password", (_,"password")=>"new-password", ("name",_)=>"name", _=>"off" }/></div>}
}

pub(crate) fn form_actions(back: &'static str, label: &'static str) -> impl IntoView {
    view! {<div class="form-actions"><a href=back class="button secondary">"Batal"</a><button type="submit" class="button primary">{label}</button></div>}
}

fn user_form(
    who: &Identity,
    user: Option<User>,
    roles: Vec<Role>,
    options: crate::organization::Options,
) -> impl IntoView {
    let is_new = user.is_none();
    let user = user.unwrap_or(User {
        id: 0,
        name: String::new(),
        email: String::new(),
        division: String::new(),
        job_title: String::new(),
        division_id: None,
        job_title_id: None,
        job_code: None,
        division_code: None,
        role_id: 0,
        role_name: String::new(),
        active: true,
    });
    let role_options = roles.into_iter().map(|role|view!{<option value=role.id selected=role.id==user.role_id>{role.name}</option>}).collect_view();
    view! {
        <a class="back-link" href="/users">"← Kembali ke daftar user"</a>
        <div class="editor-layout"><form method="post" action="/users/save" class="panel editor-form">
            <span class="section-index">"01 / Identitas pengguna"</span><h2>"Informasi akun"</h2>{csrf(&who.csrf)}<input type="hidden" name="id" value=user.id/>
            {field("Nama lengkap","name",user.name,"text",true)}
            {field("Alamat email","email",user.email,"email",true)}
            {crate::organization::select("Divisi","division_id",options.divisions,user.division_id,user.division)}
            {crate::organization::select("Jabatan","job_title_id",options.job_titles,user.job_title_id,user.job_title)}
            <div class="field"><label for="role_id">"Role"</label><select id="role_id" name="role_id" required><option value="" disabled selected=user.role_id==0>"Pilih role pengguna"</option>{role_options}</select></div>
            {field(if is_new {"Password awal"} else {"Password baru (opsional)"},"password",String::new(),"password",is_new)}
            <p class="field-hint">{if is_new {"Gunakan minimal 12 karakter. Bagikan password awal melalui saluran pribadi."} else {"Kosongkan jika tidak diganti. Mengganti password akan mengakhiri sesi login user ini."}}</p>
            <label class="check-line"><input type="checkbox" name="active" checked=user.active/>"User aktif"</label>
            {form_actions("/users","Simpan user")}
        </form><aside class="editor-aside"><span class="section-index">"Catatan akses"</span><h2>"Satu akun, satu role."</h2><p>"Menu dan tindakan pengguna mengikuti izin dari role yang dipilih."</p><p>"Akun kamu sendiri tidak dapat dinonaktifkan atau dipindahkan role dari halaman ini."</p></aside></div>
    }
}

fn roles_page(who: &Identity, rows: Vec<Role>) -> impl IntoView {
    let edit = who.can_edit("/roles");
    let count = rows.len();
    let content = rows.into_iter().map(|role| {
        let editable = edit && role.id!=1;
        view!{<tr><td><strong>{role.name}</strong>{(role.id==1).then(||view!{<small class="cell-note">"Role sistem"</small>})}</td><td class="description-cell">{role.description}</td><td>{role.users}" user"</td><td><div class="row-actions"><a class="text-button" href=format!("/roles/{}/permissions",role.id)>{if editable {"Atur akses"} else {"Lihat akses"}}</a>
            {editable.then(||view!{<a class="text-button" href=format!("/roles/{}/edit",role.id)>"Edit"</a>})}
            {(editable && role.users==0 && role.id!=who.user.role_id).then(||delete_form("/roles/delete",role.id,&who.csrf,format!("Hapus role {}?",role.id)))}</div></td></tr>}
    }).collect_view();
    view! {
        {toolbar("Tambah role","/roles/new",edit,count)}
        <section class="panel table-panel"><div class="table-scroll" role="region" aria-label="Daftar role" tabindex="0"><table><thead><tr><th scope="col">"Role"</th><th scope="col">"Tanggung jawab"</th><th scope="col">"Pengguna"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{content}</tbody></table></div><p class="panel-footnote">"Role baru dimulai tanpa akses. Role yang masih digunakan tidak dapat dihapus."</p></section>
        <div class="scope-note"><strong>"Edit mencakup tambah, ubah, dan hapus"</strong><p>"Berikan izin Edit pada Master Role hanya kepada pengguna yang boleh mengatur akses anggota tim."</p></div>
    }
}

fn role_form(who: &Identity, role: Option<Role>) -> impl IntoView {
    let role = role.unwrap_or(Role {
        id: 0,
        name: String::new(),
        description: String::new(),
        users: 0,
    });
    view! {
        <a class="back-link" href="/roles">"← Kembali ke daftar role"</a>
        <form method="post" action="/roles/save" class="panel editor-form narrow-form">{csrf(&who.csrf)}<input type="hidden" name="id" value=role.id/>
            <span class="section-index">"Identitas role"</span><h2>"Tanggung jawab tim"</h2>
            {field("Nama role","name",role.name,"text",true)}
            <div class="field"><label for="description">"Deskripsi tanggung jawab"</label><textarea id="description" name="description" rows="4" maxlength="240">{role.description}</textarea></div>
            <p class="field-hint">"Setelah role dibuat, lanjutkan dengan memilih izin per menu."</p>
            {form_actions("/roles","Simpan role")}
        </form>
    }
}

fn permission_checkbox(
    name: String,
    checked: bool,
    disabled: bool,
    label: String,
) -> impl IntoView {
    view! {<label class="permission-check"><span class="sr-only">{label}</span><input type="checkbox" name=name checked=checked disabled=disabled/></label>}
}

fn permissions_page(who: &Identity, role: Role, permissions: Vec<Permission>) -> impl IntoView {
    let editable = who.can_edit("/roles") && role.id != 1;
    let system = role.id == 1;
    let count = permissions.len();
    let rows = permissions.into_iter().map(|p|view!{
        <tr data-permission-row><td><strong>{p.menu.name.clone()}</strong><small class="cell-note">{p.menu.path}</small></td><td>{p.menu.section}</td><td class="check-cell">{permission_checkbox(format!("show_{}",p.menu.id),p.show,!editable,format!("Tampilkan {}",p.menu.name))}</td><td class="check-cell">{permission_checkbox(format!("read_{}",p.menu.id),p.read,!editable,format!("Baca {}",p.menu.name))}</td><td class="check-cell">{permission_checkbox(format!("edit_{}",p.menu.id),p.edit,!editable,format!("Edit {}",p.menu.name))}</td><td>{status(p.menu.active)}</td></tr>
    }).collect_view();
    view! {
        <a class="back-link" href="/roles">"← Kembali ke daftar role"</a>
        <div class="permission-summary"><div><span class="section-index">"Role yang diatur"</span><h2>{role.name}</h2><p>{role.description}</p></div><span>{count}" menu tersedia"</span></div>
        {system.then(||view!{<div class="notice">"Super Admin selalu memiliki akses penuh. Hak role sistem ini dilindungi."</div>})}
        <form method="post" action=format!("/roles/{}/permissions",role.id) class="panel table-panel">{csrf(&who.csrf)}
            <p class="mobile-table-hint">"Geser tabel ke samping untuk melihat seluruh izin."</p>
            <div class="table-scroll" role="region" aria-label="Matriks hak akses role" tabindex="0"><table class="permission-table"><thead><tr><th scope="col">"Menu"</th><th scope="col">"Grup"</th><th scope="col">"Tampil"</th><th scope="col">"Baca"</th><th scope="col">"Edit"</th><th scope="col">"Status menu"</th></tr></thead><tbody>{rows}</tbody></table></div>
            {editable.then(||view!{<div class="form-actions table-actions"><a href="/roles" class="button secondary">"Batal"</a><button type="submit" class="button primary">"Simpan hak akses"</button></div>})}
        </form>
        <dl class="permission-legend"><div><dt>"Tampil"</dt><dd>"Menampilkan menu di sidebar. Memerlukan izin Baca."</dd></div><div><dt>"Baca"</dt><dd>"Membuka halaman, termasuk lewat URL langsung. Boleh aktif tanpa Tampil."</dd></div><div><dt>"Edit"</dt><dd>"Menambah, mengubah, dan menghapus data. Memerlukan izin Baca."</dd></div></dl>
    }
}

fn menus_page(who: &Identity, rows: Vec<Menu>) -> impl IntoView {
    let edit = who.can_edit("/menus");
    let count = rows.len();
    let content = rows.into_iter().map(|menu|view!{
        <tr><td class="numeric">{format!("{:02}",menu.position)}</td><td><strong>{menu.name}</strong><small class="cell-note">{if menu.system {"Menu sistem"} else {"Menu tambahan"}}</small></td><td><code>{menu.path}</code></td><td>{menu.section}</td><td>{status(menu.active)}</td><td><div class="row-actions">{edit.then(||view!{<a href=format!("/menus/{}/edit",menu.id) class="text-button">"Edit"</a>})}{(edit && !menu.system).then(||delete_form("/menus/delete",menu.id,&who.csrf,format!("Hapus menu {} beserta pengaturan aksesnya?",menu.id)))}</div></td></tr>
    }).collect_view();
    view! {
        {toolbar("Tambah menu","/menus/new",edit,count)}
        <section class="panel table-panel"><div class="table-scroll" role="region" aria-label="Daftar menu" tabindex="0"><table><thead><tr><th scope="col">"Urutan"</th><th scope="col">"Menu"</th><th scope="col">"Alamat"</th><th scope="col">"Grup"</th><th scope="col">"Status"</th><th scope="col">"Tindakan"</th></tr></thead><tbody>{content}</tbody></table></div><p class="panel-footnote">"Menu baru hanya dapat diakses Super Admin sampai kamu memberikan izin pada role lain."</p></section>
        <div class="scope-note"><strong>"Navigasi mengikuti role"</strong><p>"Nama, grup, dan urutan dapat diubah. Menu tambahan dapat dinonaktifkan; menu sistem tetap tersedia untuk pengelolaan workspace."</p></div>
    }
}

fn menu_form(who: &Identity, menu: Option<Menu>) -> impl IntoView {
    let menu = menu.unwrap_or(Menu {
        id: 0,
        name: String::new(),
        path: String::new(),
        section: "Workspace".into(),
        position: 50,
        active: true,
        system: false,
    });
    view! {
        <a class="back-link" href="/menus">"← Kembali ke daftar menu"</a>
        <div class="editor-layout"><form method="post" action="/menus/save" class="panel editor-form">{csrf(&who.csrf)}<input type="hidden" name="id" value=menu.id/>
            <span class="section-index">"Pengaturan navigasi"</span><h2>"Informasi menu"</h2>
            {field("Nama menu","name",menu.name,"text",true)}
            <div class="field"><label for="path">"Alamat halaman"</label><input id="path" name="path" value=menu.path readonly=menu.system required maxlength="80" placeholder="/workspace/nama-menu"/></div>
            <p class="field-hint">{if menu.system {"Alamat menu sistem tetap agar halaman pengelolaan selalu dapat ditemukan."} else {"Gunakan /workspace/nama-menu. Halaman baru memiliki keadaan kosong sampai konten modul dibuat."}}</p>
            {field("Grup navigasi","section",menu.section,"text",true)}
            <div class="field"><label for="position">"Urutan"</label><input id="position" name="position" type="number" min="0" max="9999" value=menu.position required/></div>
            <label class="check-line"><input type="checkbox" name="active" checked=menu.active/>"Menu aktif"</label>
            {form_actions("/menus","Simpan menu")}
        </form><aside class="editor-aside"><span class="section-index">"Setelah disimpan"</span><h2>"Pilih siapa yang boleh mengakses."</h2><p>"Menu baru dimulai tanpa akses untuk role biasa. Buka Master Role, lalu atur izin Tampil, Baca, dan Edit."</p></aside></div>
    }
}

fn profile(who: &Identity, local_password: bool) -> impl IntoView {
    let rows = who.permissions.iter().map(|p|view!{
        <tr><td><strong>{p.menu.name.clone()}</strong></td><td>{yes_no(p.show && p.menu.active)}</td><td>{yes_no(p.read && p.menu.active)}</td><td>{yes_no(p.edit && p.menu.active)}</td></tr>
    }).collect_view();
    view! {
        <div class="profile-summary"><span class="avatar large" aria-hidden="true">{initials(&who.user.name)}</span><div><h2>{who.user.name.clone()}</h2><p>{who.user.email.clone()}</p></div><span class="role-label">{who.user.role_name.clone()}</span></div>
        <div class="dashboard-columns profile-columns">
            <section class="panel table-panel"><div class="panel-heading"><div><span class="section-index">"01 / Hak akses akun"</span><h2>"Akses saya"</h2></div></div><div class="table-scroll" role="region" aria-label="Hak akses saya" tabindex="0"><table><thead><tr><th scope="col">"Menu"</th><th scope="col">"Tampil"</th><th scope="col">"Baca"</th><th scope="col">"Edit"</th></tr></thead><tbody>{rows}</tbody></table></div><p class="panel-footnote">"Hubungi administrator jika kamu memerlukan perubahan akses."</p></section>
            {local_password.then(||view!{<form class="panel editor-form" method="post" action="/profile/password">{csrf(&who.csrf)}<span class="section-index">"02 / Password"</span><h2>"Ganti password"</h2>
                {field("Password saat ini","current_password",String::new(),"password",true)}
                {field("Password baru","password",String::new(),"password",true)}
                {field("Ulangi password baru","confirm",String::new(),"password",true)}
                <p class="field-hint">"Minimal 12 karakter. Sesi login lain akan diakhiri."</p><button type="submit" class="button primary">"Perbarui password"</button>
            </form>})}
            {(!local_password).then(||view!{<section class="panel editor-form"><h2>"Password lokal belum diatur"</h2><p>"Hubungi administrator untuk mengatur password akun ini."</p></section>})}
        </div>
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "Ya" } else { "Tidak" }
}

pub fn login_document(token: &str, notice: Option<&str>) -> String {
    Owner::new().with(|| {
        let message = match notice {
            Some("invalid")=>Some("Email atau password belum benar, atau akun belum aktif."),
            Some("expired")=>Some("Sesi form berakhir. Silakan masuk kembali."),
            Some("logout")=>Some("Kamu sudah keluar dari akun."),
            _=>None,
        };
        render(view!{
            <!DOCTYPE html><html lang="id"><head><meta charset="utf-8"/><meta name="viewport" content="width=device-width, initial-scale=1"/><title>"Masuk · IT Helpdesk"</title><link rel="stylesheet" href="/assets/app.css"/><script src="/assets/app.js" defer></script></head>
            <body class="login-body"><main class="login-layout"><section class="login-intro"><span class="brand-name">"IT Helpdesk"</span><div><span class="section-index">"Workspace tim IT"</span><h1>"Akses yang tepat.\nTim yang siap."</h1><p>"Satu tempat untuk mengatur pengguna, role, dan navigasi helpdesk kamu."</p></div><p class="login-caption">"Administrasi workspace"</p></section>
                <section class="login-form-area"><div class="login-card"><span class="section-index">"Selamat datang kembali"</span><h2>"Masuk ke workspace"</h2><p>"Gunakan akun yang diberikan administrator."</p>
                {message.map(|message|view!{<div class="notice" role="status">{message}</div>})}
                <p class="submit-status" role="status" aria-live="polite" hidden>"Memeriksa akun…"</p>
                <form method="post" action="/login">{csrf(token)}
                    {field("Email","email",String::new(),"email",true)}
                    <div class="field"><label for="password">"Password"</label><input id="password" name="password" type="password" autocomplete="current-password" required maxlength="128"/></div>
                    <button class="button primary full-width" type="submit">"Masuk ke workspace"</button>
                </form><p class="login-help">"Belum punya akun? Hubungi administrator IT kamu."</p></div></section>
            </main></body></html>
        })
    })
}

pub fn error_document(code: u16, message: &str) -> String {
    Owner::new().with(||render(view!{
        <!DOCTYPE html><html lang="id"><head><meta charset="utf-8"/><meta name="viewport" content="width=device-width, initial-scale=1"/><title>{format!("{code} · IT Helpdesk")}</title><link rel="stylesheet" href="/assets/app.css"/></head>
        <body><main class="error-page"><span class="section-index">{format!("IT Helpdesk / {code}")}</span><h1>{match code {403=>"Akses dibatasi",404=>"Halaman tidak ditemukan",422=>"Periksa kembali data form",429=>"Coba kembali nanti",_=>"Permintaan belum berhasil"}}</h1><p role="alert" data-error-message>{message.to_owned()}</p><div class="row-actions"><a class="button primary" href="/profile">"Buka profil saya"</a><a class="button secondary" href="/">"Ke workspace"</a></div></main></body></html>
    }))
}
