//! Console binding implementation

use rquickjs::function::Func;
use rquickjs::{Ctx, Object};

/// Initialize console object in the given context
pub fn init_console<'js>(ctx: Ctx<'js>) {
    let console = Object::new(ctx.clone()).unwrap();

    console
        .set(
            "log",
            Func::new(|msg: String| {
                println!("{}", msg);
            }),
        )
        .unwrap();

    console
        .set(
            "error",
            Func::new(|msg: String| {
                eprintln!("{}", msg);
            }),
        )
        .unwrap();

    console
        .set(
            "warn",
            Func::new(|msg: String| {
                eprintln!("Warning: {}", msg);
            }),
        )
        .unwrap();

    console
        .set(
            "info",
            Func::new(|msg: String| {
                println!("{}", msg);
            }),
        )
        .unwrap();

    ctx.globals().set("console", console).unwrap();
}
