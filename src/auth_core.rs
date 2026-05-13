use bcrypt::verify;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthPage {
    Login,
    Success,
}

#[derive(Debug, Clone)]
pub enum AuthOutcome {
    Success,
    Failure(String),
    LockedOut(String),
}

#[derive(Debug, Clone)]
pub struct AuthCore {
    page: AuthPage,
    attempts: u32,
    max_attempts: u32,
    users: HashMap<String, String>,
}

impl AuthCore {
    pub fn new(users: HashMap<String, String>, max_attempts: u32) -> Self {
        Self {
            page: AuthPage::Login,
            attempts: 0,
            max_attempts,
            users,
        }
    }

    pub fn page(&self) -> AuthPage {
        self.page
    }

    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    pub fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    pub fn set_page(&mut self, page: AuthPage) {
        self.page = page;
    }

    pub fn authenticate(&self, login: &str, password: &str) -> bool {
        if let Some(stored_hash) = self.users.get(login) {
            verify(password, stored_hash).unwrap_or(false)
        } else {
            false
        }
    }

    pub fn user_exists(&self, login: &str) -> bool {
        self.users.contains_key(login)
    }

    pub fn try_login(&mut self, login: &str, password: &str) -> AuthOutcome {
        if self.attempts >= self.max_attempts {
            return AuthOutcome::LockedOut(
                "🔒 Доступ заблокирован: превышено число попыток.".to_string(),
            );
        }

        if self.authenticate(login, password) {
            self.page = AuthPage::Success;
            return AuthOutcome::Success;
        }

        self.attempts += 1;
        let mut msg = "❌ Неверный логин или пароль.".to_string();
        if self.user_exists(login) {
            msg.push_str("\n⚠️ Пользователь существует, но пароль неверен.");
        } else {
            msg.push_str("\n❓ Пользователь не найден.");
        }
        if self.attempts < self.max_attempts {
            msg.push_str(&format!(
                "\nОсталось попыток: {}",
                self.max_attempts - self.attempts
            ));
        }

        AuthOutcome::Failure(msg)
    }
}

pub fn decode_fuzz_triplet(data: &[u8]) -> Option<(String, String, String)> {
    let mut parts = if data.contains(&0) {
        data.splitn(3, |byte| *byte == 0)
            .map(|chunk| String::from_utf8_lossy(chunk).to_string())
            .collect::<Vec<_>>()
    } else {
        data.splitn(3, |byte| *byte == b'\n')
            .map(|chunk| String::from_utf8_lossy(chunk).to_string())
            .collect::<Vec<_>>()
    }
    .into_iter();

    let login = parts.next()?;
    let password = parts.next()?;
    let hash = parts.next()?;
    Some((login, password, hash))
}

pub fn run_fuzz_case(data: &[u8]) {
    let Some((login, password, hash)) = decode_fuzz_triplet(data) else {
        return;
    };

    let mut users = HashMap::new();
    users.insert(login.clone(), hash);
    let mut auth = AuthCore::new(users, 3);

    let _ = auth.authenticate(&login, &password);

    for action in data.iter().copied().take(32) {
        match action % 4 {
            0 => {
                let _ = auth.try_login(&login, &password);
            }
            1 => {
                auth.set_page(AuthPage::Login);
            }
            2 => {
                let _ = auth.user_exists(&login);
            }
            _ => {
                let _ = auth.page();
                let _ = auth.attempts();
                let _ = auth.max_attempts();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bcrypt::{hash, DEFAULT_COST};

    #[test]
    fn login_success_changes_page() {
        let mut users = HashMap::new();
        users.insert(
            "admin".to_string(),
            hash("12345", DEFAULT_COST).expect("hash should be created"),
        );
        let mut auth = AuthCore::new(users, 3);

        let result = auth.try_login("admin", "12345");
        assert!(matches!(result, AuthOutcome::Success));
        assert_eq!(auth.page(), AuthPage::Success);
    }

    #[test]
    fn lockout_after_max_attempts() {
        let mut users = HashMap::new();
        users.insert(
            "admin".to_string(),
            hash("12345", DEFAULT_COST).expect("hash should be created"),
        );
        let mut auth = AuthCore::new(users, 2);

        let _ = auth.try_login("admin", "wrong");
        let _ = auth.try_login("admin", "wrong");
        let result = auth.try_login("admin", "12345");

        assert!(matches!(result, AuthOutcome::LockedOut(_)));
    }
}
