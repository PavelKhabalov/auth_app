//! GUI-форма аутентификации с поддержкой страниц (Login / Success)

use iced::{
    widget::{
        button, column, container, row, text, text_input,
    },
    Application, Command, Element, Theme,
};
use bcrypt::verify;
use bcrypt::{hash, DEFAULT_COST};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Message {
    LoginChanged(String),
    PasswordChanged(String),
    Authenticate,
    Reset,
    GoBack, // для возврата на форму
}

#[derive(Debug, Clone, PartialEq)]
enum Page {
    Login,
    Success,
}

pub struct AuthForm {
    page: Page,
    login: String,
    password: String,
    auth_result: Option<String>,
    attempts: u32,
    max_attempts: u32,
    users: HashMap<String, String>,
}

impl AuthForm {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        // 🔑 Вставьте ВАШИ корректные bcrypt-хэши!
        users.insert("admin".to_string(), hash("12345", DEFAULT_COST).unwrap());
        users.insert("user".to_string(), hash("12345", DEFAULT_COST).unwrap());

        Self {
            page: Page::Login,
            login: String::new(),
            password: String::new(),
            auth_result: None,
            attempts: 0,
            max_attempts: 3,
            users,
        }
    }

    fn authenticate(&self) -> bool {
        if let Some(stored_hash) = self.users.get(&self.login) {
            verify(&self.password, stored_hash).unwrap_or(false)
        } else {
            false
        }
    }

    fn user_exists(&self) -> bool {
        self.users.contains_key(&self.login)
    }
}

impl Application for AuthForm {
    type Executor = iced::executor::Default;
    type Flags = ();
    type Message = Message;
    type Theme = Theme;

    fn new(_flags: ()) -> (Self, Command<Self::Message>) {
        (Self::new(), Command::none())
    }

    fn title(&self) -> String {
        match self.page {
            Page::Login => String::from("Аутентификация — Debian 12"),
            Page::Success => String::from("Добро пожаловать!"),
        }
    }

    fn update(&mut self, message: Message) -> Command<Self::Message> {
        match self.page {
            Page::Login => match message {
                Message::LoginChanged(login) => {
                    self.login = login;
                    self.auth_result = None;
                }
                Message::PasswordChanged(password) => {
                    self.password = password;
                    self.auth_result = None;
                }
                Message::Authenticate => {
                    if self.attempts >= self.max_attempts {
                        self.auth_result = Some("🔒 Доступ заблокирован: превышено число попыток.".to_string());
                        return Command::none();
                    }

                    if self.authenticate() {
                        self.page = Page::Success; // ✅ Переход на страницу успеха
                    } else {
                        self.attempts += 1;
                        let mut msg = "❌ Неверный логин или пароль.".to_string();
                        if self.user_exists() {
                            msg.push_str("\n⚠️ Пользователь существует, но пароль неверен.");
                        } else {
                            msg.push_str("\n❓ Пользователь не найден.");
                        }
                        if self.attempts < self.max_attempts {
                            msg.push_str(&format!("\nОсталось попыток: {}", self.max_attempts - self.attempts));
                        }
                        self.auth_result = Some(msg);
                    }
                }
                Message::Reset => {
                    self.login.clear();
                    self.password.clear();
                    self.auth_result = Some("Поля очищены.".to_string());
                }
                Message::GoBack => {
                    // Игнорируется на странице входа
                }
            },
            Page::Success => match message {
                Message::GoBack => {
                    self.page = Page::Login;
                    self.login.clear();
                    self.password.clear();
                    self.auth_result = None;
                    // ⚠️ Сброс попыток — по желанию (здесь не сбрасываем, как в ТЗ)
                }
                _ => {} // игнорируем остальные сообщения на странице успеха
            },
        }
        Command::none()
    }

    fn view(&self) -> Element<Message> {
        match self.page {
            Page::Login => {
                let login_input = text_input("Логин", &self.login)
                    .on_input(Message::LoginChanged)
                    .padding(10)
                    .size(16);

                let password_input = text_input("Пароль", &self.password)
                    .on_input(Message::PasswordChanged)
                    .padding(10)
                    .size(16)
                    .secure(true);

                let login_button = button("Войти")
                    .on_press(Message::Authenticate)
                    .padding([8, 16]);

                let reset_button = button("Сброс")
                    .on_press(Message::Reset)
                    .padding([8, 16]);

                let button_row = row![login_button, reset_button].spacing(20);

                let mut content = column![
                    text("Система аутентификации").size(24),
                    login_input,
                    password_input,
                    button_row
                ]
                .spacing(20)
                .padding(30)
                .max_width(400)
                .align_items(iced::Alignment::Start);

                if let Some(ref result) = self.auth_result {
                    content = content.push(text(result).size(14));
                }

                container(content)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .center_x()
                    .center_y()
                    .into()
            }
            Page::Success => {
                let success_text = text("✅ Вход успешен!\nДобро пожаловать в систему.")
                    .size(20)
                    .width(iced::Length::Fill)
                    .horizontal_alignment(iced::alignment::Horizontal::Center);

                let back_button = button("Назад к входу")
                    .on_press(Message::GoBack)
                    .padding([10, 20]);

                let content = column![success_text, back_button]
                    .spacing(30)
                    .padding(50)
                    .align_items(iced::Alignment::Center);

                container(content)
                    .width(iced::Length::Fill)
                    .height(iced::Length::Fill)
                    .center_x()
                    .center_y()
                    .into()
            }
        }
    }
}
