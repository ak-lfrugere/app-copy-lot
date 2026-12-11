//! Results window: one row per file, coloured by status, and the media found.
//!
//! A modal window over the main window, following `docs/mockups/Results.dc.html`.
//! The list view has no built-in row colours: they are set while each cell is drawn
//! (custom draw).

use std::rc::Rc;

use winsafe::{self as w, co, gui, prelude::*};

use crate::files::{EXTENSION, Line, Status};
use crate::media::Media;

/// Text colours, dark enough to read on white.
const BLACK: w::COLORREF = w::COLORREF::from_rgb(0x1a, 0x1a, 0x1a);
const GREEN: w::COLORREF = w::COLORREF::from_rgb(0x10, 0x7c, 0x10);
const ORANGE: w::COLORREF = w::COLORREF::from_rgb(0x9a, 0x5b, 0x00);
const RED: w::COLORREF = w::COLORREF::from_rgb(0xc4, 0x2b, 0x1c);

/// Index of the Media column, which stays black: the media do not depend on the status.
const MEDIA_COLUMN: i32 = 1;

/// Shows the results of a run and waits until the window is closed.
pub fn show(parent: &impl GuiParent, lines: Vec<Line>) -> w::AnyResult<()> {
    let wnd = gui::WindowModal::new(gui::WindowModalOpts {
        title: "Results",
        size: gui::dpi(560, 380),
        ..Default::default()
    });
    let list = gui::ListView::<()>::new(
        &wnd,
        gui::ListViewOpts {
            position: gui::dpi(20, 16),
            size: gui::dpi(520, 280),
            columns: &[
                ("File", gui::dpi_x(220)),
                ("Media", gui::dpi_x(130)),
                ("Status", gui::dpi_x(160)),
            ],
            ..Default::default()
        },
    );
    let mut total = Media::default();
    for line in &lines {
        if let Some(Ok(media)) = &line.media {
            total.add(media);
        }
    }
    let summary = match total.label() {
        label if label.is_empty() => "Media found: none".to_string(),
        label => format!("Media found: {label}"),
    };
    let _summary = gui::Label::new(
        &wnd,
        gui::LabelOpts {
            text: &summary,
            position: gui::dpi(20, 322),
            ..Default::default()
        },
    );
    let close = gui::Button::new(
        &wnd,
        gui::ButtonOpts {
            text: "Close",
            position: gui::dpi(440, 314),
            width: gui::dpi_x(100),
            height: gui::dpi_y(30),
            control_style: co::BS::DEFPUSHBUTTON,
            ..Default::default()
        },
    );

    // One colour per row, computed once; read by the custom draw handler.
    let colours: Rc<Vec<w::COLORREF>> = Rc::new(lines.iter().map(|l| colour(&l.status)).collect());

    // Rows can only be added once the list view exists, when the window is created.
    let list2 = list.clone();
    wnd.on().wm_create(move |_| {
        for line in &lines {
            let file = format!("{}.{EXTENSION}", line.name);
            let media = media_text(line);
            let status = line.status.label();
            list2
                .items()
                .add(&[file.as_str(), media.as_str(), status.as_str()], None, ())?;
        }
        Ok(0)
    });

    // Custom draw: ask to be called for each row, then for each cell, and set the
    // text colour of the cell.
    list.on().nm_custom_draw(move |draw| {
        let stage = draw.mcd.dwDrawStage;
        if stage == co::CDDS::PREPAINT {
            return Ok(co::CDRF::NOTIFYITEMDRAW);
        }
        if stage == co::CDDS::ITEMPREPAINT {
            return Ok(co::CDRF::NOTIFYSUBITEMDRAW);
        }
        if stage == (co::CDDS::ITEMPREPAINT | co::CDDS::SUBITEM) {
            draw.clrText = if draw.iSubItem == MEDIA_COLUMN {
                BLACK
            } else {
                colours.get(draw.mcd.dwItemSpec).copied().unwrap_or(BLACK)
            };
            return Ok(co::CDRF::NEWFONT);
        }
        Ok(co::CDRF::DODEFAULT)
    });

    let wnd2 = wnd.clone();
    close.on().bn_clicked(move || {
        wnd2.close();
        Ok(())
    });

    wnd.show_modal(parent)
}

/// Green: copied or would be copied; orange: skipped; red: not found or failed.
fn colour(status: &Status) -> w::COLORREF {
    match status {
        Status::Copied | Status::Copyable => GREEN,
        Status::AlreadyPresent => ORANGE,
        Status::NotFound | Status::InvalidName | Status::Error(_) => RED,
    }
}

/// Text of the Media column: empty for a file not found, `—` for no media.
fn media_text(line: &Line) -> String {
    match &line.media {
        None => String::new(),
        Some(Err(_)) => "Cannot read".to_string(),
        Some(Ok(media)) => match media.label() {
            label if label.is_empty() => "—".to_string(),
            label => label,
        },
    }
}
