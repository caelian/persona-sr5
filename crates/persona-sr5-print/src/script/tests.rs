use super::*;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use lopdf::Document;
use serde_json::json;

/// A folder with a layout, gone at the end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, script: &str) -> Self {
        let folder = format!("persona-print-{}-{name}", std::process::id());
        let folder = Folder(std::env::temp_dir().join(folder));
        std::fs::create_dir_all(&folder.0).unwrap();
        folder.with(MAIN, script.as_bytes());
        let font = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/play-sheet/fonts/DINish-Regular.ttf"
        );
        folder.with("font.ttf", &std::fs::read(font).unwrap());
        folder
    }

    fn with(&self, file: &str, data: &[u8]) {
        std::fs::write(self.0.join(file), data).unwrap();
    }

    fn draw(&self, grey: bool) -> Document {
        let pdf = draw(&self.0, &json!({ "name": "Zoë" }), german, "Zoë", grey);
        Document::load_mem(&pdf.unwrap_or_else(|error| panic!("{error}"))).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn german(english: &str) -> String {
    english.replace("Skills", "Fertigkeiten")
}

fn body(name: &str, body: &str) -> Folder {
    Folder::new(name, &format!("pub fn draw(c, given) {{ {body} }}"))
}

const ALL: &str = r#"
    mod part;
    pub fn draw(c, given) {
        c.font("plain", "font.ttf");
        let style = #{ font: "plain", size: 12, color: 0xb3161b, tracking: 0.5, slant: 0.2 };
        c.page(595, 842.0);
        c.bookmark("Übersicht");
        assert!(c.tr("Skills") == "Fertigkeiten");
        let wide = c.text(20, 40, given.name, style);
        assert!(wide == c.measure(given.name, style));
        assert!(c.fit(given.name, style, wide / 2.0) < 7.0);
        assert!(c.wrap("one two three", style, 40).len() == 3);
        assert!(c.has("plain", "ä") && !c.has("plain", "龍"));
        let square = [(0, 0), (10, 0), (10, 10), (0, 10)];
        let mark = c.mark();
        part::shapes(c, square);
        c.beneath(mark, || c.polygon(square, #{ fill: ::draw::rgb(0x00ff00) }));
        c.veiled((50, 50), (10, 90), #{ shapes: [[square, square]], rest: 0.1 }, || {
            c.lighting(|| c.glow((50, 50), 40, 0xffffff, (0.5, 0, 0)));
        });
        c.moved(100, 100, || c.turned(0.5, || c.scaled(-2, 2, || {
            c.tick("box", square, 0, 0xff0000);
            c.tick_under("box", square, (0, 0xff0000), || c.faded(50, || c.text(1, 9, "1", style)));
            c.input("box", (0, 0, 10, 5), #{ font: "plain", color: 0xff0000 }, true);
        })));
        c.page(792, 612);
        assert!(c.page_number() == 2);
        let (wide, tall) = c.picture_size("clear.png");
        c.clipped(square, || c.picture("clear.png", (0, 0), (wide * 5.0, tall * 5.0)));
        c.picture("photo.jpg", (20, 20), (30, 30));
    }
"#;

const PART: &str = "
    pub fn shapes(c, square) {
        let chance = ::draw::chance(\"a\");
        assert!(chance.draw() < 1.0);
        c.art(|| c.path([(0, 0), (1, 2, 3, 4, 5, 6)], #{ stroke: 0x0000ff, width: 2, dash: (3, 1) }));
        c.sheen(square, (0, 0), (10, 0), [(0, 0xff0000), (0.4, 0x00ff00), (1, 0x0000ff)]);
        c.fading((5, 5), (1, 9), || c.polygon(square, #{ fill: 0xff0000, stroke: 0 }));
    }
";

fn everything(name: &str) -> Folder {
    let folder = Folder::new(name, ALL);
    folder.with("part.rn", PART.as_bytes());
    let clear = RgbaImage::from_fn(4, 2, |x, _| Rgba([255, 0, 0, x as u8 * 60]));
    let clear = DynamicImage::from(clear);
    let photo = DynamicImage::from(clear.to_rgb8());
    clear.save(folder.0.join("clear.png")).unwrap();
    let photo_file = folder.0.join("photo.jpg");
    photo
        .save_with_format(photo_file, ImageFormat::Jpeg)
        .unwrap();
    folder
}

/// The drawing commands of a page.
fn commands(pdf: &Document, page: u32) -> String {
    let content = pdf.get_page_content(pdf.get_pages()[&page]);
    String::from_utf8(content).unwrap()
}

#[test]
fn all_there_is_can_be_drawn() {
    let pdf = everything("all").draw(false);
    assert_eq!(pdf.get_pages().len(), 2);
    let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
    let texts = streams.filter_map(|s| s.decompressed_content().ok());
    let texts = texts.filter_map(|text| String::from_utf8(text).ok());
    // To search and copy it: "ë".
    assert!(
        texts
            .into_iter()
            .any(|t| t.contains("beginbfchar") && t.contains("<00eb>"))
    );
    for page in [1, 2] {
        let commands = commands(&pdf, page);
        let count = |what: &str| commands.split_whitespace().filter(|c| *c == what).count();
        assert_eq!(count("q"), count("Q"), "{commands}");
        assert_eq!(count("BDC"), count("EMC"));
    }
    // What was drawn beneath comes first.
    let first = commands(&pdf, 1);
    assert!(first.find("0.000 1.000 0.000 rg").unwrap() < first.find("/Art").unwrap());
    let named = |key: &[u8], name: &str| {
        let objects = pdf.objects.values().filter_map(|o| o.as_dict().ok());
        let texts = objects.filter_map(|d| d.get(key).ok());
        let texts = texts.filter_map(|text| lopdf::decode_text_string(text).ok());
        texts.filter(|text| text == name).count()
    };
    let lit = first.split_once("/L gs").unwrap().1;
    assert!(lit.trim_start().starts_with("/G0 sh"), "{lit}");
    // Boxes of the same name are ticked one by one.
    assert_eq!((named(b"T", "box"), named(b"T", "box 2")), (1, 1));
    // One to type in too, with a font that has more letters than the sheet uses.
    assert_eq!(named(b"T", "box 3"), 1);
    let dicts = || pdf.objects.values().filter_map(|o| o.as_dict().ok());
    let is = |d: &lopdf::Dictionary, key: &[u8], name: &[u8]| {
        d.get(key)
            .and_then(|v| v.as_name())
            .is_ok_and(|v| v == name)
    };
    let input = dicts().find(|d| is(d, b"FT", b"Tx")).unwrap();
    let look = input.get(b"DA").and_then(|look| look.as_str()).unwrap();
    assert_eq!(look, b"/T0 0 Tf 1.000 0.000 0.000 rg");
    let font = dicts().find(|d| is(d, b"Encoding", b"WinAnsiEncoding"));
    let widths = font.unwrap().get(b"Widths").and_then(|w| w.as_array());
    let widths = widths.unwrap();
    assert_eq!(widths.len(), 224);
    // "€" and "ü".
    assert!(
        [0x80, 0xfc]
            .iter()
            .all(|code| widths[code - 32].as_float().unwrap() > 0.0)
    );
    // What a sheet switches off in the reader it puts back.
    let code = |script: &lopdf::Object| {
        let code = script.as_dict().and_then(|script| script.get(b"JS"));
        String::from_utf8(code.and_then(|code| code.as_str()).unwrap().into()).unwrap()
    };
    let catalog = pdf.catalog().unwrap();
    let opened = code(catalog.get(b"OpenAction").unwrap());
    let closing = catalog.get(b"AA").and_then(|on| on.as_dict()?.get(b"WC"));
    assert!(opened.contains("app.runtimeHighlight = false;"));
    assert!(opened.contains("var restoreHighlight = "));
    assert_eq!(code(closing.unwrap()), "restoreHighlight();");
    // Acrobat's own drawing of a box is a square in the color of the mark.
    let boxes = pdf.objects.values().filter_map(|o| o.as_dict().ok());
    let boxes: Vec<_> = boxes.filter(|d| d.has(b"MK")).collect();
    assert_eq!(boxes.len(), 2);
    for one in boxes {
        let sign = one.get(b"MK").and_then(|mk| mk.as_dict()?.get(b"CA"));
        assert_eq!(sign.and_then(|sign| sign.as_str()).unwrap(), b"n");
        let look = one.get(b"DA").and_then(|look| look.as_str()).unwrap();
        assert_eq!(look, b"/ZaDb 0 Tf 1.000 0.000 0.000 rg");
    }
    // Only the drawing on a ticked box needs the fonts and all else of the page.
    let forms = pdf.objects.values().filter_map(|o| o.as_stream().ok());
    let forms = forms.filter(|s| {
        s.dict
            .get(b"Resources")
            .is_ok_and(|r| r.as_reference().is_ok())
    });
    assert_eq!(forms.count(), 1);
    assert_eq!(named(b"Title", "Übersicht"), 1);
    // The picture, what shows of it, and the photo.
    let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
    let images = streams.filter(|s| s.dict.has_type(b"XObject") && s.dict.has(b"Width"));
    assert_eq!(images.count(), 3);
}

#[test]
fn a_picture_can_be_in_the_data() {
    let photo = DynamicImage::new_rgb8(4, 5);
    let file = |format| {
        let mut file = std::io::Cursor::new(Vec::new());
        photo.write_to(&mut file, format).unwrap();
        BASE64_STANDARD.encode(file.into_inner())
    };
    let plain = GIVEN_JPEG.to_owned() + &file(ImageFormat::Jpeg);
    let masked = format!("{plain}{GIVEN_MASK}{}", file(ImageFormat::Png));
    for (url, masks) in [(plain, 0), (masked, 1)] {
        let script = format!(
            "c.page(9, 9); assert!(c.picture_size(\"{url}\") == (4.0, 5.0)); \
             c.picture(\"{url}\", (0, 0), (4, 5));"
        );
        let pdf = body("given", &script).draw(false);
        let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
        assert_eq!(streams.filter(|s| s.dict.has(b"SMask")).count(), masks);
    }
}

/// On an e-reader a color could be too weak to read.
#[test]
fn grey_leaves_no_color() {
    let pdf = everything("grey").draw(true);
    for page in [1, 2] {
        for line in commands(&pdf, page).lines() {
            let words: Vec<_> = line.split(' ').collect();
            for (i, _) in words
                .iter()
                .enumerate()
                .filter(|(_, w)| matches!(**w, "rg" | "RG"))
            {
                assert!(
                    words[i - 3] == words[i - 2] && words[i - 2] == words[i - 1],
                    "{line}"
                );
            }
        }
    }
    for object in pdf.objects.values() {
        let Ok(stream) = object.as_stream() else {
            continue;
        };
        if stream.dict.has(b"Width") {
            let colors = stream.dict.get(b"ColorSpace").unwrap();
            assert_eq!(colors.as_name().unwrap(), b"DeviceGray");
        }
    }
}

#[test]
fn what_can_not_be_drawn_is_told() {
    let page = |rest: &str| format!("c.page(99, 99); {rest}");
    let square = "[(0, 0), (1, 0), (1, 1), (0, 1)]";
    let style = "#{ font: \"f\", size: 0 }";
    for (script, words) in [
        ("".into(), "no page"),
        (
            "c.text(1, 1, \"a\", #{ font: \"none\" })".into(),
            "no page yet",
        ),
        ("c.bookmark(\"a\")".into(), "no page yet"),
        ("c.page(0, 99)".into(), "a page of 0 x 99 points"),
        (
            page("c.text(1, 1, \"a\", #{ font: \"none\" })"),
            "no font \"none\"",
        ),
        (page("c.text(1, 1, \"a\", #{})"), "a text needs a font"),
        (
            page(&format!(
                "c.font(\"f\", \"font.ttf\"); c.text(1, 1, \"a\", {style})"
            )),
            "size 0",
        ),
        (
            "c.font(\"f\", \"font.ttf\"); c.font(\"f\", \"font.ttf\")".into(),
            "already is a font",
        ),
        ("c.font(\"f\", \"layout.rn\")".into(), "no TrueType font"),
        (
            "c.font(\"f\", \"../secret.ttf\")".into(),
            "not in the folder",
        ),
        (
            "c.font(\"f\", \"C:/Windows/Fonts/arial.ttf\")".into(),
            "not in the folder",
        ),
        (
            "c.font(\"f\", \"/etc/secret.ttf\")".into(),
            "not in the folder",
        ),
        ("c.picture_size(\"font.ttf\")".into(), "font.ttf: "),
        ("c.picture_size(\"none.png\")".into(), "none.png: "),
        (
            format!("c.picture_size(\"{GIVEN_JPEG}AAAA\")"),
            "data:image/jpeg: ",
        ),
        (
            page("c.polygon([(1, 2, 3)], #{ fill: 0 })"),
            "a point has two numbers",
        ),
        (
            page("c.polygon([(1, 2, 3, 4, 5, 6)], #{ fill: 0 })"),
            "begins with a point",
        ),
        (page("c.polygon([], #{ fill: 0 })"), "without points"),
        (page("c.polygon([(1, 2)], #{})"), "a fill or a stroke"),
        (
            page("c.polygon([(1, \"a\")], #{ fill: 0 })"),
            "a number is needed here",
        ),
        (
            page("c.path([(0.0 / 0.0, 1)], #{ stroke: 0 })"),
            "no number to draw with",
        ),
        (
            page("c.path([(1e300, 1)], #{ stroke: 0 })"),
            "no number to draw with",
        ),
        (
            page(&format!("c.sheen({square}, (0, 0), (1, 1), [(0, 0)])")),
            "two or more colors",
        ),
        (page("c.tick(\"a\", [(0, 0)], 0, 0)"), "4 corners, not 1"),
        (
            page("c.input(\"a\", (0, 0), #{ font: \"f\" }, true)"),
            "(x, y, width, height)",
        ),
        (
            page("c.moved(1, 1, || c.page(99, 99))"),
            "within another drawing",
        ),
        (page("c.beneath(9999, || ())"), "not on this page"),
        ("nothing()".into(), "layout.rn:1"),
        ("let a = ;".into(), "layout.rn:1"),
    ] {
        let folder = body("told", &script);
        let error = draw(&folder.0, &json!({}), german, "", false).expect_err(&script);
        assert!(error.contains(words), "{script}: {error}");
    }
}

#[test]
fn a_layout_is_stopped_instead_of_the_app() {
    let limits = Limits {
        time: Duration::from_millis(300),
        steps: 5_000_000,
        memory: 8 << 20,
        drawn: 1 << 20,
    };
    let patient = Limits {
        time: LIMITS.time,
        steps: LIMITS.steps,
        ..limits
    };
    let font = "c.font(\"f\", \"font.ttf\"); let n = 0; loop { n += 1; c.measure(`${n}`, #{ font: \"f\" }); }";
    let sheen = "c.page(9, 9); let all = [(0, 0), (1, 0)]; for i in 0..20000 { all.push((1, 0)); }
        loop { c.sheen([(0, 0)], (0, 0), (1, 1), all); }";
    let deep = "fn deep(c) { c.moved(1, 1, || deep(c)); } c.page(99, 99); deep(c)";
    for (script, limits, words) in [
        ("loop {}", limits, "exhausted the budget"),
        (
            "loop { c.page_number(); }",
            Limits {
                steps: usize::MAX,
                ..limits
            },
            "longer than 0.3 seconds",
        ),
        (
            "let a = []; loop { a.push(\"some more memory\".to_string()); }",
            patient,
            "memory",
        ),
        ("loop { c.page(99, 99); }", patient, "draws too much"),
        (
            "c.page(99, 99); loop { c.bookmark(\"some more memory\"); }",
            patient,
            "draws too much",
        ),
        (font, patient, "draws too much"),
        (sheen, patient, "draws too much"),
        (deep, patient, "nested too deeply"),
    ] {
        let folder = body("stopped", script);
        let error = drawn(&folder.0, &json!({}), german, false, limits).err();
        let error = error.unwrap_or_else(|| panic!("{script}"));
        assert!(error.to_lowercase().contains(words), "{script}: {error}");
    }
}
