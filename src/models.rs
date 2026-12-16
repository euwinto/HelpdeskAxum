use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub division: String,
    pub job_title: String,
    pub division_id: Option<i64>,
    pub job_title_id: Option<i64>,
    pub job_code: Option<String>,
    pub division_code: Option<String>,
    pub role_id: i64,
    pub role_name: String,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub users: i64,
}

#[derive(Clone, Debug)]
pub struct Menu {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub section: String,
    pub position: i64,
    pub active: bool,
    pub system: bool,
}

#[derive(Clone, Debug)]
pub struct Permission {
    pub menu: Menu,
    pub show: bool,
    pub read: bool,
    pub edit: bool,
}

#[derive(Clone)]
pub struct Identity {
    pub user: User,
    pub csrf: String,
    pub permissions: Vec<Permission>,
}

impl Identity {
    pub fn can_read(&self, path: &str) -> bool {
        self.permissions
            .iter()
            .any(|p| p.menu.path == path && p.menu.active && p.read)
    }

    pub fn can_edit(&self, path: &str) -> bool {
        self.permissions
            .iter()
            .any(|p| p.menu.path == path && p.menu.active && p.read && p.edit)
    }
}

#[derive(Default, Deserialize)]
pub struct PageQuery {
    #[serde(default)]
    pub q: String,
    pub notice: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct UserForm {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub email: String,
    pub division_id: Option<i64>,
    pub job_title_id: Option<i64>,
    pub role_id: i64,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub active: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct RoleForm {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub description: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct MenuForm {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub path: String,
    pub section: String,
    pub position: i64,
    #[serde(default)]
    pub active: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct DeleteForm {
    pub id: i64,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct CsrfForm {
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct PasswordForm {
    pub current_password: String,
    pub password: String,
    pub confirm: String,
    pub csrf: String,
}

#[derive(Clone, Debug)]
pub struct Application {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub active: bool,
    pub records: i64,
}

#[derive(Clone, Debug)]
pub struct Trouble {
    pub ticket_id: Option<i64>,
    pub id: i64,
    pub application_id: i64,
    pub application_code: String,
    pub application_name: String,
    pub trouble: String,
    pub troubleshooting: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Default, Clone, Deserialize)]
pub struct TroubleQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub date_from: String,
    #[serde(default)]
    pub date_to: String,
    pub application_id: Option<i64>,
    pub page: Option<i64>,
    pub notice: Option<String>,
}

pub struct TroubleList {
    pub records: Vec<Trouble>,
    pub applications: Vec<Application>,
    pub query: TroubleQuery,
    pub total: i64,
    pub documented: i64,
    pub represented_applications: i64,
    pub page: i64,
    pub ticket_module: bool,
}

#[derive(Deserialize)]
pub struct ApplicationForm {
    #[serde(default)]
    pub id: i64,
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub active: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct ApplicationMenuForm {
    pub application_id: i64,
    pub name: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct TroubleForm {
    #[serde(default)]
    pub id: i64,
    pub application_id: i64,
    pub trouble: String,
    #[serde(default)]
    pub troubleshooting: String,
    pub csrf: String,
}

#[derive(Clone, Debug)]
pub struct Knowledge {
    pub id: i64,
    pub application_id: i64,
    pub application_code: String,
    pub application_name: String,
    pub menu: Option<String>,
    pub title: String,
    pub content: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: String,
    pub updated_at: String,
}

pub struct KnowledgeList {
    pub rows: Vec<Knowledge>,
    pub applications: Vec<Application>,
    pub menus: Vec<KnowledgeMenu>,
    pub query: TroubleQuery,
    pub total: i64,
    pub page: i64,
}

#[derive(Clone, Debug)]
pub struct KnowledgeMenu {
    pub application_id: i64,
    pub name: String,
}

#[derive(Deserialize)]
pub struct KnowledgeForm {
    #[serde(default)]
    pub id: i64,
    pub application_id: i64,
    #[serde(default)]
    pub menu: String,
    pub title: String,
    pub content: String,
    pub csrf: String,
}

#[derive(Clone, Debug)]
pub struct Ticket {
    pub approval_users: [Option<i64>; 4],
    pub waiting_for: Option<String>,
    pub ts_note_id: Option<i64>,
    pub id: i64,
    pub application_id: i64,
    pub application: String,
    pub kind: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub requester_id: Option<i64>,
    pub requester_name: String,
    pub spv_approved_by: Option<i64>,
    pub assigned_to: Option<i64>,
    pub assigned_name: String,
    pub resolution: String,
    pub resolved_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub resolved_at: String,
}

pub struct TicketEvent {
    pub actor: String,
    pub from_status: Option<String>,
    pub status: String,
    pub note: String,
    pub created_at: String,
}

pub struct TicketDetail {
    pub technical: bool,
    pub ticket: Ticket,
    pub events: Vec<TicketEvent>,
}

#[derive(Default, Clone, Deserialize)]
pub struct TicketQuery {
    pub notice: Option<String>,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub date_from: String,
    #[serde(default)]
    pub date_to: String,
    #[serde(default)]
    pub status: String,
    pub application_id: Option<i64>,
    pub page: Option<i64>,
}

pub struct TicketList {
    pub rows: Vec<Ticket>,
    pub apps: Vec<Application>,
    pub query: TicketQuery,
    pub total: i64,
    pub summary: TicketSummary,
    pub page: i64,
    pub context: String,
}

pub struct TicketSummary {
    pub ready: i64,
    pub working: i64,
    pub applications: i64,
    pub resolved_by_me: i64,
}

#[derive(Deserialize)]
pub struct TicketForm {
    pub application_id: i64,
    pub kind: String,
    pub title: String,
    pub description: String,
    pub csrf: String,
}

#[derive(Deserialize)]
pub struct TicketAction {
    pub id: i64,
    pub return_to: Option<String>,
    pub action: String,
    #[serde(default)]
    pub note: String,
    pub csrf: String,
}
