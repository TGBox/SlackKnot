fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/SlackKnot.ico");
        if let Err(err) = res.compile() {
            println!("cargo:warning=App-Icon konnte nicht eingebettet werden: {err}");
        }
    }
}