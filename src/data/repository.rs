use super::schema::initialize_database;
use crate::domain::models::{AuditLog, Emission, Role, Source, User};
use crate::domain::security::compute_sha256;
use chrono::Local;
use rusqlite::{params, Connection, Result};

pub struct Repository {
    conn: Connection,
}

impl Repository {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        initialize_database(&conn)?;
        Ok(Self { conn })
    }

    pub fn authenticate(&self, username: &str, password: &str) -> Option<User> {
        let hash = compute_sha256(password);
        self.conn
            .query_row(
                "SELECT ID_User, Username, Role FROM Users WHERE Username = ?1 AND PasswordHash = ?2",
                params![username.trim(), hash],

                |row| {
                    let role_str: String = row.get(2)?;
                    Ok(User {
                        id_user: row.get(0)?,
                        username: row.get(1)?,
                        role: Role::from_db(&role_str),
                    })
                },
            )
            .ok()
    }

    pub fn write_audit(&self, username: &str, action: &str, entity: &str, details: &str) {
        let ts = Local::now().format("%d.%m.%Y %H:%M:%S").to_string();
        let _ = self.conn.execute(
            "INSERT INTO AuditLogs (Timestamp, Username, Action, EntityName, Details) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![ts, username, action, entity, details],
        );
    }

    pub fn get_sources(&self) -> Vec<Source> {
        let Ok(mut stmt) = self
            .conn
            .prepare_cached("SELECT ID_Source, Name, Address FROM Sources ORDER BY ID_Source")
        else {
            return Vec::new();
        };
        stmt.query_map([], |r| {
            Ok(Source {
                id_source: r.get(0)?,
                name: r.get(1)?,
                address: r.get(2)?,
            })
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn add_source(&self, actor: &str, name: &str, address: &str) {
        if self
            .conn
            .execute(
                "INSERT INTO Sources (Name, Address) VALUES (?1, ?2)",
                params![name.trim(), address.trim()],
            )
            .is_ok()
        {
            self.write_audit(
                actor,
                "Добавление",
                "Sources",
                &format!("Добавлен источник «{}» ({})", name.trim(), address.trim()),
            );
        }
    }

    pub fn update_source(&self, actor: &str, id: i32, name: &str, address: &str) {
        if self
            .conn
            .execute(
                "UPDATE Sources SET Name = ?1, Address = ?2 WHERE ID_Source = ?3",
                params![name.trim(), address.trim(), id],
            )
            .is_ok()
        {
            self.write_audit(
                actor,
                "Редактирование",
                "Sources",
                &format!(
                    "Обновлен источник #{}: «{}» ({})",
                    id,
                    name.trim(),
                    address.trim()
                ),
            );
        }
    }

    pub fn delete_source(&self, actor: &str, id: i32, name: &str) {
        if self
            .conn
            .execute("DELETE FROM Sources WHERE ID_Source = ?1", params![id])
            .is_ok()
        {
            self.write_audit(
                actor,
                "Удаление",
                "Sources",
                &format!("Удален источник «{}» (ID={})", name, id),
            );
        }
    }

    pub fn get_emissions(&self, filter_source_id: Option<i32>) -> Vec<Emission> {
        let sql = if filter_source_id.is_some() {
            "SELECT e.ID_Emission, e.ID_Source, s.Name, e.Count, e.Text, e.Date
             FROM Emissions e JOIN Sources s ON e.ID_Source = s.ID_Source
             WHERE e.ID_Source = ?1 ORDER BY e.ID_Emission"
        } else {
            "SELECT e.ID_Emission, e.ID_Source, s.Name, e.Count, e.Text, e.Date
             FROM Emissions e JOIN Sources s ON e.ID_Source = s.ID_Source
             ORDER BY e.ID_Emission"
        };

        let Ok(mut stmt) = self.conn.prepare_cached(sql) else {
            return Vec::new();
        };
        let mapper = |r: &rusqlite::Row| {
            Ok(Emission {
                id_emission: r.get(0)?,
                id_source: r.get(1)?,
                source_name: r.get(2)?,
                count: r.get(3)?,
                text: r.get(4)?,
                date: r.get(5)?,
            })
        };

        if let Some(sid) = filter_source_id {
            stmt.query_map(params![sid], mapper)
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        } else {
            stmt.query_map([], mapper)
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        }
    }

    pub fn add_emission(&self, actor: &str, id_source: i32, text: &str, count: f64, date: &str) {
        let substance = if text.trim().is_empty() {
            "Не указано"
        } else {
            text.trim()
        };
        if self
            .conn
            .execute(
                "INSERT INTO Emissions (ID_Source, Count, Text, Date) VALUES (?1, ?2, ?3, ?4)",
                params![id_source, count, substance, date.trim()],
            )
            .is_ok()
        {
            self.write_audit(
                actor,
                "Добавление",
                "Emissions",
                &format!(
                    "Добавлен выброс: {}, {:.2} т. (Источник ID={})",
                    substance, count, id_source
                ),
            );
        }
    }

    pub fn update_emission(
        &self,
        actor: &str,
        id: i32,
        id_source: i32,
        text: &str,
        count: f64,
        date: &str,
    ) {
        let substance = if text.trim().is_empty() {
            "Не указано"
        } else {
            text.trim()
        };
        if self
            .conn
            .execute(
                "UPDATE Emissions SET ID_Source = ?1, Count = ?2, Text = ?3, Date = ?4 WHERE ID_Emission = ?5",
                params![id_source, count, substance, date.trim(), id],
            )
            .is_ok()
        {
            self.write_audit(
                actor,
                "Редактирование",
                "Emissions",
                &format!("Обновлен выброс #{}: {}, {:.2} т.", id, substance, count),
            );
        }
    }

    pub fn delete_emission(&self, actor: &str, id: i32, text: &str, count: f64) {
        if self
            .conn
            .execute("DELETE FROM Emissions WHERE ID_Emission = ?1", params![id])
            .is_ok()
        {
            self.write_audit(
                actor,
                "Удаление",
                "Emissions",
                &format!("Удален выброс #{}: {} ({:.2} т.)", id, text, count),
            );
        }
    }

    pub fn get_extreme_emissions(&self, find_max: bool) -> Vec<Emission> {
        let sql = if find_max {
            "SELECT e.ID_Emission, e.ID_Source, s.Name, e.Count, e.Text, e.Date
             FROM Emissions e JOIN Sources s ON e.ID_Source = s.ID_Source
             WHERE e.Count = (SELECT MAX(Count) FROM Emissions)"
        } else {
            "SELECT e.ID_Emission, e.ID_Source, s.Name, e.Count, e.Text, e.Date
             FROM Emissions e JOIN Sources s ON e.ID_Source = s.ID_Source
             WHERE e.Count = (SELECT MIN(Count) FROM Emissions)"
        };
        let Ok(mut stmt) = self.conn.prepare_cached(sql) else {
            return Vec::new();
        };
        stmt.query_map([], |r| {
            Ok(Emission {
                id_emission: r.get(0)?,
                id_source: r.get(1)?,
                source_name: r.get(2)?,
                count: r.get(3)?,
                text: r.get(4)?,
                date: r.get(5)?,
            })
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn get_sum_by_source(&self, id_source: i32) -> f64 {
        self.conn
            .query_row(
                "SELECT COALESCE(SUM(Count), 0.0) FROM Emissions WHERE ID_Source = ?1",
                params![id_source],
                |r| r.get(0),
            )
            .unwrap_or(0.0)
    }

    pub fn get_users(&self) -> Vec<User> {
        let Ok(mut stmt) = self
            .conn
            .prepare_cached("SELECT ID_User, Username, Role FROM Users ORDER BY ID_User")
        else {
            return Vec::new();
        };
        stmt.query_map([], |r| {
            let role_str: String = r.get(2)?;
            Ok(User {
                id_user: r.get(0)?,
                username: r.get(1)?,
                role: Role::from_db(&role_str),
            })
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
    }

    pub fn add_user(
        &self,
        actor: &str,
        username: &str,
        password: &str,
        role: Role,
    ) -> std::result::Result<(), &'static str> {
        if username.trim().is_empty() || password.is_empty() {
            return Err("Заполните логин и пароль.");
        }
        let res = self.conn.execute(
            "INSERT INTO Users (Username, PasswordHash, Role) VALUES (?1, ?2, ?3)",
            params![username.trim(), compute_sha256(password), role.as_db()],
        );
        match res {
            Ok(_) => {
                self.write_audit(
                    actor,
                    "Добавление",
                    "Users",
                    &format!(
                        "Создан пользователь {} (роль: {})",
                        username.trim(),
                        role.as_db()
                    ),
                );
                Ok(())
            }
            Err(_) => Err("Пользователь с таким логином уже существует."),
        }
    }

    pub fn toggle_role(&self, actor: &str, target: &User) -> std::result::Result<(), &'static str> {
        if target.username == actor {
            return Err("Нельзя изменить роль собственной учетной записи.");
        }
        let admin_count: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM Users WHERE Role = 'Admin'", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        if target.role == Role::Admin && admin_count <= 1 {
            return Err("В системе должен оставаться хотя бы один администратор.");
        }
        let new_role = if target.role == Role::Admin {
            Role::User
        } else {
            Role::Admin
        };
        let _ = self.conn.execute(
            "UPDATE Users SET Role = ?1 WHERE ID_User = ?2",
            params![new_role.as_db(), target.id_user],
        );
        self.write_audit(
            actor,
            "Редактирование",
            "Users",
            &format!(
                "Пользователю {} назначена роль {}",
                target.username,
                new_role.as_db()
            ),
        );
        Ok(())
    }

    pub fn reset_password(&self, actor: &str, target: &User, new_pass: &str) {
        if new_pass.is_empty() {
            return;
        }
        let _ = self.conn.execute(
            "UPDATE Users SET PasswordHash = ?1 WHERE ID_User = ?2",
            params![compute_sha256(new_pass), target.id_user],
        );
        self.write_audit(
            actor,
            "Редактирование",
            "Users",
            &format!("Обновлен пароль пользователя {}", target.username),
        );
    }

    pub fn delete_user(&self, actor: &str, target: &User) -> std::result::Result<(), &'static str> {
        if target.username == actor {
            return Err("Нельзя удалить собственную учетную запись.");
        }
        let admin_count: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM Users WHERE Role = 'Admin'", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        if target.role == Role::Admin && admin_count <= 1 {
            return Err("Нельзя удалить последнего администратора.");
        }
        let _ = self.conn.execute(
            "DELETE FROM Users WHERE ID_User = ?1",
            params![target.id_user],
        );
        self.write_audit(
            actor,
            "Удаление",
            "Users",
            &format!("Удалена учетная запись {}", target.username),
        );
        Ok(())
    }

        pub fn get_audit_logs(&self, filter_user: Option<&str>) -> Vec<AuditLog> {
        let (sql, param) = match filter_user {
            Some(u) if u != "Все пользователи" => (
                "SELECT ID_Log, Timestamp, Username, Action, EntityName, Details FROM AuditLogs WHERE Username = ?1 ORDER BY ID_Log DESC",
                Some(u),
            ),
            _ => (
                "SELECT ID_Log, Timestamp, Username, Action, EntityName, Details FROM AuditLogs ORDER BY ID_Log DESC",
                None,
            ),
        };
        let Ok(mut stmt) = self.conn.prepare_cached(sql) else {
            return Vec::new();
        };
        let mapper = |r: &rusqlite::Row| {
            Ok(AuditLog {
                id_log: r.get(0)?,
                timestamp: r.get(1)?,
                username: r.get(2)?,
                action: r.get(3)?,
                entity_name: r.get(4)?,
                details: r.get(5)?,
            })
        };
        if let Some(u) = param {
            stmt.query_map(params![u], mapper)
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        } else {
            stmt.query_map([], mapper)
                .map(|rows| rows.filter_map(Result::ok).collect())
                .unwrap_or_default()
        }
    }

    pub fn clear_audit(&self, actor: &str) {
        let _ = self.conn.execute("DELETE FROM AuditLogs", []);
        self.write_audit(
            actor,
            "Очистка",
            "AuditLogs",
            "Журнал аудита очищен администратором",
        );
    }
}
