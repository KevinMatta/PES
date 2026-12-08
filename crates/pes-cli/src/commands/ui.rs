use crate::cli::{UiAction, UiArgs};
use anyhow::Result;
use pes_ui::Page;

pub fn run_ui(args: UiArgs) -> Result<i32> {
    match args.action {
        UiAction::Open { url } => {
            pes_ui::start()?;
            Page::attach()?.open(&url)?;
            println!("opened {url}");
        }
        UiAction::Snapshot => println!("{}", Page::attach()?.snapshot()?),
        UiAction::Click { target } => {
            Page::attach()?.click(&target)?;
            println!("clicked {target}");
        }
        UiAction::Fill { target, text, enter } => {
            Page::attach()?.fill(&target, &text, enter)?;
            println!("filled {target}");
        }
        UiAction::Expect { text } => {
            Page::attach()?.expect(&text)?;
            println!("found {text}");
        }
        UiAction::Screenshot { file } => {
            Page::attach()?.screenshot(&file)?;
            println!("saved {}", file.display());
        }
        UiAction::Errors => {
            let errors = Page::attach()?.errors()?;
            for error in &errors {
                println!("{error}");
            }
            println!("{} error(s)", errors.len());
            return Ok(i32::from(!errors.is_empty()));
        }
        UiAction::Close => {
            let closed = pes_ui::stop()?;
            println!("{}", if closed { "browser closed" } else { "no browser was open" });
        }
    }
    Ok(0)
}
