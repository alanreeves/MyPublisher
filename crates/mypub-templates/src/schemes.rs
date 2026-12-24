use mypub_model::{ColorScheme, FontScheme};

fn scheme(
    name: &str,
    main: (u8, u8, u8),
    a1: (u8, u8, u8),
    a2: (u8, u8, u8),
    a3: (u8, u8, u8),
    a4: (u8, u8, u8),
    a5: (u8, u8, u8),
) -> ColorScheme {
    ColorScheme {
        name: name.into(),
        main,
        accent1: a1,
        accent2: a2,
        accent3: a3,
        accent4: a4,
        accent5: a5,
        hyperlink: (5, 99, 193),
        followed_hyperlink: (149, 79, 114),
        text_dark: (32, 31, 30),
        background_light: (255, 255, 255),
    }
}

pub fn built_in_color_schemes() -> Vec<ColorScheme> {
    vec![
        ColorScheme::office_teal(),
        scheme("Aqua", (0, 142, 160), (40, 180, 196), (0, 96, 114), (118, 199, 192), (242, 169, 0), (88, 115, 130)),
        scheme("Alpine", (34, 87, 122), (56, 163, 165), (87, 204, 153), (128, 237, 153), (38, 70, 83), (233, 196, 106)),
        scheme("Berry", (158, 27, 83), (216, 71, 122), (115, 38, 115), (244, 162, 97), (74, 35, 90), (192, 57, 43)),
        scheme("Bluebird", (27, 79, 148), (66, 133, 244), (100, 181, 246), (25, 118, 210), (255, 179, 0), (55, 71, 79)),
        scheme("Cascade", (0, 105, 92), (0, 137, 123), (77, 182, 172), (38, 166, 154), (255, 138, 101), (69, 90, 100)),
        scheme("Citrus", (230, 126, 34), (241, 196, 15), (46, 204, 113), (211, 84, 0), (39, 174, 96), (127, 140, 141)),
        scheme("Civic", (44, 62, 80), (192, 57, 43), (41, 128, 185), (142, 68, 173), (39, 174, 96), (211, 84, 0)),
        scheme("Clover", (45, 106, 79), (64, 145, 108), (82, 183, 136), (116, 198, 157), (27, 67, 50), (212, 163, 115)),
        scheme("Coral", (231, 111, 81), (244, 162, 97), (233, 196, 106), (42, 157, 143), (38, 70, 83), (181, 101, 118)),
        scheme("Emerald", (16, 124, 65), (0, 158, 115), (46, 139, 87), (240, 173, 78), (33, 97, 140), (93, 109, 126)),
        scheme("Garnet", (139, 30, 63), (178, 58, 72), (219, 84, 97), (60, 21, 24), (243, 222, 138), (126, 127, 154)),
        scheme("Lagoon", (15, 76, 117), (50, 130, 184), (187, 225, 250), (27, 38, 44), (0, 180, 216), (144, 224, 239)),
        scheme("Marigold", (217, 119, 6), (245, 158, 11), (180, 83, 9), (120, 53, 15), (16, 185, 129), (55, 65, 81)),
        scheme("Meadow", (96, 108, 56), (40, 54, 24), (221, 161, 94), (188, 108, 37), (163, 177, 138), (88, 129, 87)),
        scheme("Midnight", (29, 53, 87), (69, 123, 157), (168, 218, 220), (230, 57, 70), (241, 250, 238), (43, 45, 66)),
        scheme("Orchid", (123, 44, 191), (157, 78, 221), (199, 125, 255), (90, 24, 154), (255, 158, 0), (60, 9, 108)),
        scheme("Parrot", (0, 128, 128), (255, 99, 71), (255, 195, 0), (46, 139, 87), (70, 130, 180), (147, 112, 219)),
        scheme("Pebble", (74, 78, 105), (154, 140, 152), (201, 173, 167), (34, 34, 59), (107, 112, 92), (165, 165, 141)),
        scheme("Periwinkle", (78, 84, 200), (143, 148, 251), (108, 99, 255), (63, 61, 86), (255, 101, 132), (0, 191, 166)),
        scheme("Saffron", (196, 69, 54), (237, 221, 212), (25, 114, 120), (40, 61, 59), (119, 46, 37), (224, 159, 62)),
        scheme("Sage", (82, 121, 111), (132, 169, 140), (53, 79, 82), (47, 62, 70), (202, 210, 197), (212, 163, 115)),
        scheme("Slate", (51, 65, 85), (100, 116, 139), (14, 165, 233), (99, 102, 241), (245, 158, 11), (15, 23, 42)),
        scheme("Sunset", (181, 23, 158), (247, 37, 133), (114, 9, 183), (58, 12, 163), (67, 97, 238), (76, 201, 240)),
        scheme("Publisher Classic Teal", (0, 114, 87), (0, 153, 122), (0, 82, 62), (224, 122, 95), (61, 64, 91), (242, 204, 143)),
    ]
}

pub fn built_in_font_schemes() -> Vec<FontScheme> {
    let pairs = [
        ("Office", "Calibri Light, Segoe UI, Arial, sans-serif", "Calibri, Segoe UI, Arial, sans-serif"),
        ("Classic Editorial", "Georgia, Times New Roman, serif", "Calibri, Segoe UI, Arial, sans-serif"),
        ("Executive", "Cambria, Georgia, serif", "Segoe UI, Calibri, sans-serif"),
        ("Modern Sans", "Segoe UI, Helvetica Neue, Arial, sans-serif", "Segoe UI, Arial, sans-serif"),
        ("Newsletter", "Times New Roman, Georgia, serif", "Georgia, Times New Roman, serif"),
        ("Impact Poster", "Impact, Arial Black, sans-serif", "Trebuchet MS, Arial, sans-serif"),
        ("Civic", "Trebuchet MS, Segoe UI, sans-serif", "Georgia, serif"),
        ("Foundry", "Garamond, Georgia, serif", "Verdana, Arial, sans-serif"),
        ("Technical", "Consolas, Courier New, monospace", "Segoe UI, Arial, sans-serif"),
        ("Metro", "Segoe UI Light, Arial, sans-serif", "Segoe UI, Arial, sans-serif"),
        ("Apex", "Franklin Gothic Medium, Arial Black, sans-serif", "Arial, sans-serif"),
        ("Solstice", "Palatino Linotype, Georgia, serif", "Tahoma, sans-serif"),
        ("Urban", "Arial Black, Impact, sans-serif", "Verdana, sans-serif"),
        ("Bookish", "Book Antiqua, Palatino, serif", "Garamond, Georgia, serif"),
        ("Minimalist", "Helvetica Neue, Arial, sans-serif", "Helvetica Neue, Arial, sans-serif"),
        ("Handbill", "Comic Sans MS, Trebuchet MS, cursive", "Trebuchet MS, sans-serif"),
    ];
    pairs
        .into_iter()
        .map(|(name, h, b)| FontScheme {
            name: name.into(),
            heading_font: h.into(),
            body_font: b.into(),
        })
        .collect()
}
