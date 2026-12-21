mod file_manager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //TODO: move file manager service to its own daemon?
    let _conn = match zbus::block_on(
        zbus::connection::Builder::session()
            .allow_name_replacements(false)
            .replace_existing_names(false)
            .name("org.freedesktop.FileManager1")
            .serve_at("/org/freedesktop/FileManager1", file_manager::FileManager)
            .build(),
    ) {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!(
                "files-rsdev-applet: org.freedesktop.FileManager1 is unavailable: {err}"
            );
            return Ok(());
        }
    };

    files_rsdev::desktop()
}
