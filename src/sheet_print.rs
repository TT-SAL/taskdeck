//! The recovery sheet through the operating system's print dialog, from
//! memory and never through a file (SYNC.md §5.5, V3-15, DEV-SHEET-001):
//! Windows through the common print dialog and GDI text, macOS through
//! `NSPrintOperation`. Linux has no print dialog TaskDeck can call without a
//! new dependency (notes.md b3-2): the sheet is copied by hand there.
//!
//! The sheet's text lives only in `Zeroizing` buffers here and in the
//! system's own print objects; it is never logged, written to a file by
//! TaskDeck, or put on the clipboard.

use taskdeck_device::SheetData;
use zeroize::Zeroizing;

/// Whether this system has a print dialog TaskDeck uses.
pub fn available() -> bool {
    cfg!(any(windows, target_os = "macos"))
}

/// The sheet's lines as printed: the seed groups, the relay address, the
/// recovery and release fingerprints, the date.
pub fn lines(sheet: &SheetData) -> Zeroizing<Vec<String>> {
    let mut out = Zeroizing::new(vec![
        "TaskDeck recovery sheet".to_string(),
        String::new(),
        "Keep this sheet somewhere safe, apart from its second copy.".to_string(),
        "It is the only way back to the board if every device is lost.".to_string(),
        String::new(),
        "Recovery seed:".to_string(),
    ]);
    for line in sheet.seed_groups.lines() {
        out.push(format!("    {line}"));
    }
    out.push(String::new());
    out.push(format!("Relay address: {}", sheet.relay_address));
    out.push(format!("Recovery key: {}", sheet.recovery_fp));
    out.push(format!("Release key: {}", sheet.release_fp));
    out.push(format!("Date: {}", sheet.date));
    out
}

/// Shows the system's print dialog and prints the sheet on the printer the
/// user picks (two copies proposed). A cancelled dialog is `Ok`. Runs on the
/// UI thread: the dialog is modal.
pub fn print(sheet: &SheetData) -> Result<(), String> {
    let lines = lines(sheet);
    imp::print(&lines)
}

#[cfg(windows)]
mod imp {
    use windows::Win32::Graphics::Gdi::{DeleteDC, GetDeviceCaps, HDC, LOGPIXELSX, LOGPIXELSY, TextOutW};
    use windows::Win32::Storage::Xps::{DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
    use windows::Win32::UI::Controls::Dialogs::{PD_NOPAGENUMS, PD_NOSELECTION, PD_RETURNDC, PRINTDLGW, PrintDlgW};
    use windows::core::PCWSTR;
    use zeroize::Zeroizing;

    pub fn print(lines: &[String]) -> Result<(), String> {
        let mut dialog = PRINTDLGW {
            lStructSize: std::mem::size_of::<PRINTDLGW>() as u32,
            Flags: PD_RETURNDC | PD_NOPAGENUMS | PD_NOSELECTION,
            nCopies: 2,
            ..Default::default()
        };
        // SAFETY: `dialog` is a PRINTDLGW of the right size with no owner;
        // the call fills `hDC` when it returns TRUE.
        if !unsafe { PrintDlgW(&mut dialog) }.as_bool() {
            return Ok(());
        }
        let hdc = dialog.hDC;
        if hdc.is_invalid() {
            return Err("The printer could not be opened.".into());
        }
        let result = print_on(hdc, lines);
        // SAFETY: `hdc` is the printer DC the dialog created for us.
        let _ = unsafe { DeleteDC(hdc) };
        result
    }

    fn print_on(hdc: HDC, lines: &[String]) -> Result<(), String> {
        let name: Vec<u16> = "TaskDeck recovery sheet".encode_utf16().chain(Some(0)).collect();
        let doc = DOCINFOW {
            cbSize: std::mem::size_of::<DOCINFOW>() as i32,
            lpszDocName: PCWSTR(name.as_ptr()),
            // No output file: the job goes to the printer (never a file).
            lpszOutput: PCWSTR::null(),
            ..Default::default()
        };
        // SAFETY: `hdc` is a live printer DC; `doc` and `name` outlive the call.
        if unsafe { StartDocW(hdc, &doc) } <= 0 {
            return Err("The printer did not start the job.".into());
        }
        // SAFETY: as above; a page of the job just started.
        if unsafe { StartPage(hdc) } <= 0 {
            // SAFETY: ends the job started above.
            let _ = unsafe { EndDoc(hdc) };
            return Err("The printer did not start a page.".into());
        }
        // SAFETY: reads two capabilities of the live DC.
        let (dpi_x, dpi_y) = unsafe { (GetDeviceCaps(Some(hdc), LOGPIXELSX), GetDeviceCaps(Some(hdc), LOGPIXELSY)) };
        let (left, mut y, step) = (dpi_x, dpi_y, (dpi_y / 4).max(1));
        for line in lines {
            let wide: Zeroizing<Vec<u16>> = Zeroizing::new(line.encode_utf16().collect());
            if !wide.is_empty() {
                // SAFETY: draws `wide` on the page of the live DC.
                let _ = unsafe { TextOutW(hdc, left, y, &wide) };
            }
            y += step;
        }
        // SAFETY: ends the page and the job started above.
        unsafe {
            EndPage(hdc);
            EndDoc(hdc);
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2::encode::{Encode, Encoding};
    use objc2::msg_send;
    use objc2::rc::{Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use zeroize::Zeroizing;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Point {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Size {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Rect {
        origin: Point,
        size: Size,
    }
    // SAFETY: the layouts are CGPoint, CGSize and CGRect on 64-bit macOS.
    unsafe impl Encode for Point {
        const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
    }
    // SAFETY: as above.
    unsafe impl Encode for Size {
        const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
    }
    // SAFETY: as above.
    unsafe impl Encode for Rect {
        const ENCODING: Encoding = Encoding::Struct("CGRect", &[Point::ENCODING, Size::ENCODING]);
    }

    /// `NSUTF8StringEncoding`.
    const UTF8: usize = 4;

    pub fn print(lines: &[String]) -> Result<(), String> {
        let failed = || "The print dialog could not be shown.".to_string();
        let (Some(string_class), Some(view_class), Some(font_class), Some(op_class)) = (
            AnyClass::get(c"NSString"),
            AnyClass::get(c"NSTextView"),
            AnyClass::get(c"NSFont"),
            AnyClass::get(c"NSPrintOperation"),
        ) else {
            return Err(failed());
        };
        let text = Zeroizing::new(lines.join("\n"));
        // SAFETY: `alloc` then `initWithBytes:length:encoding:` copies the
        // UTF-8 bytes into a new retained NSString (or nil).
        let string: Option<Retained<AnyObject>> = unsafe {
            let raw: Allocated<AnyObject> = msg_send![string_class, alloc];
            msg_send![raw, initWithBytes: text.as_ptr().cast::<core::ffi::c_void>(), length: text.len(), encoding: UTF8]
        };
        let string = string.ok_or_else(failed)?;
        let frame = Rect { origin: Point { x: 0.0, y: 0.0 }, size: Size { width: 468.0, height: 648.0 } };
        // SAFETY: a new NSTextView of that frame, retained (or nil); this runs
        // on the main thread, where AppKit objects are made.
        let view: Option<Retained<AnyObject>> = unsafe {
            let raw: Allocated<AnyObject> = msg_send![view_class, alloc];
            msg_send![raw, initWithFrame: frame]
        };
        let view = view.ok_or_else(failed)?;
        // SAFETY: `setString:` copies the string; `userFixedPitchFontOfSize:`
        // returns an autoreleased font (or nil, which `setFont:` accepts).
        unsafe {
            let () = msg_send![&*view, setString: &*string];
            let font: *mut AnyObject = msg_send![font_class, userFixedPitchFontOfSize: 13.0f64];
            if !font.is_null() {
                let () = msg_send![&*view, setFont: font];
            }
        }
        // SAFETY: `printOperationWithView:` returns an autoreleased operation
        // (or nil); `runOperation` shows the print panel modally and prints.
        let ran: Bool = unsafe {
            let op: *mut AnyObject = msg_send![op_class, printOperationWithView: &*view];
            if op.is_null() {
                return Err(failed());
            }
            let () = msg_send![op, setShowsPrintPanel: Bool::YES];
            let () = msg_send![op, setShowsProgressPanel: Bool::YES];
            msg_send![op, runOperation]
        };
        let _ = ran;
        // SAFETY: clears the view's copy of the text before it is released.
        unsafe {
            let empty: *mut AnyObject = msg_send![string_class, string];
            if !empty.is_null() {
                let () = msg_send![&*view, setString: empty];
            }
        }
        Ok(())
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    pub fn print(_lines: &[String]) -> Result<(), String> {
        Err("This system offers no print dialog to TaskDeck: copy the sheet by hand.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The printed sheet carries what SYNC.md §5.5 lists, from memory.
    #[test]
    fn the_printed_sheet_holds_the_seed_and_the_fingerprints() {
        let sheet = SheetData {
            seed_groups: Zeroizing::new("ABCD EFGH\nJKMN PQRS".into()),
            relay_address: "relay.example.org/b/d".into(),
            recovery_fp: "rfp".into(),
            release_fp: "lfp".into(),
            date: chrono::NaiveDate::from_ymd_opt(2026, 11, 28).expect("a date"),
        };
        let lines = lines(&sheet);
        assert!(lines.iter().any(|l| l.trim() == "ABCD EFGH"));
        assert!(lines.iter().any(|l| l.trim() == "JKMN PQRS"));
        assert!(lines.iter().any(|l| l.contains("relay.example.org/b/d")));
        assert!(lines.iter().any(|l| l.contains("rfp")) && lines.iter().any(|l| l.contains("lfp")));
        assert!(lines.iter().any(|l| l.contains("2026-11-28")));
        assert_eq!(available(), cfg!(any(windows, target_os = "macos")));
    }
}
