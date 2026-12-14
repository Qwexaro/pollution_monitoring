#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Admin,
    User,
}

impl Role {
    pub fn from_db(s: &str) -> Self {
        if s == "Admin" { Self::Admin } else { Self::User }
    }

    pub fn as_db(&self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::User => "User",
        }
    }

    pub fn as_ru(&self) -> &'static str {
        match self {
            Self::Admin => "Администратор",
            Self::User => "Оператор",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Source {
    pub id_source: i32,
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug)]
pub struct Emission {
    pub id_emission: i32,
    pub id_source: i32,
    pub source_name: String,
    pub count: f64,
    pub text: String,
    pub date: String,
}

#[derive(Clone, Debug)]
pub struct User {
    pub id_user: i32,
    pub username: String,
    pub role: Role,
}

#[derive(Clone, Debug)]
pub struct AuditLog {
    pub id_log: i32,
    pub timestamp: String,
    pub username: String,
    pub action: String,
    pub entity_name: String,
    pub details: String,
}
