mod gui;

use iced::Application; // ← ЭТО ОБЯЗАТЕЛЬНО для вызова .run()
use gui::auth_form::AuthForm;

fn main() -> iced::Result {
    AuthForm::run(iced::Settings::default())
}
