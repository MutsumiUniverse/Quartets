use adw::prelude::*;
use quartets::MutsumiLiveWindow;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    mutsumi::force_gl_renderer();

    let app = adw::Application::builder()
        .application_id("io.github.quartets.example.player")
        .build();

    app.connect_activate(move |app| {
        quartets::init();
        mutsumi::init();

        let window = MutsumiLiveWindow::new(app);
        window.set_title(Some("Quartets"));
        window.set_default_width(1280);
        window.set_default_height(720);
        window.present();
    });

    app.run_with_args::<&str>(&[]);
}
