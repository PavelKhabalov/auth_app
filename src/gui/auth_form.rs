//! GUI-форма аутентификации с поддержкой страниц (Login / Success)

use iced::{
    widget::{
        button, column, container, row, text, text_input,
    },
    Application, Command, Element, Theme,
};
use auth_app::auth_core::{AuthCore, AuthOutcome, AuthPage};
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

pub struct AuthForm {
    login: String,
    password: String,
    auth_result: Option<String>,
    core: AuthCore,
}

impl AuthForm {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        // 🔑 Вставьте ВАШИ корректные bcrypt-хэши!
        users.insert("admin".to_string(), hash("12345", DEFAULT_COST).unwrap());
        users.insert("user".to_string(), hash("12345", DEFAULT_COST).unwrap());

        Self {
            login: String::new(),
            password: String::new(),
            auth_result: None,
            core: AuthCore::new(users, 3),
        }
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
        match self.core.page() {
            AuthPage::Login => String::from("Аутентификация — Debian 12"),
            AuthPage::Success => String::from("Добро пожаловать!"),
        }
    }

    fn update(&mut self, message: Message) -> Command<Self::Message> {
        match self.core.page() {
            AuthPage::Login => match message {
                Message::LoginChanged(login) => {
                    self.login = login;
                    self.auth_result = None;
                }
                Message::PasswordChanged(password) => {
                    self.password = password;
                    self.auth_result = None;
                }
                Message::Authenticate => {
                    match self.core.try_login(&self.login, &self.password) {
                        AuthOutcome::Success => {
                            self.auth_result = None;
                        }
                        AuthOutcome::Failure(msg) | AuthOutcome::LockedOut(msg) => {
                            self.auth_result = Some(msg);
                        }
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
            AuthPage::Success => match message {
                Message::GoBack => {
                    self.core.set_page(AuthPage::Login);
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

    fn view(&self) -> Element<'_, Message> {
        match self.core.page() {
            AuthPage::Login => {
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
            AuthPage::Success => {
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
