//! A fictional vault for development and screenshots. Its password is `fictional vault`.

use crate::error::Result;
use crate::model::{Draft, Field, FieldKind, Kind};
use crate::vault::Vault;
use zeroize::Zeroizing;

pub const PASSWORD: &str = "fictional vault";

pub fn fill(vault: &mut Vault) -> Result<()> {
    use FieldKind::{Long, Secret, Text, Url};
    vault.create(PASSWORD)?;
    let folder = |vault: &mut Vault, name: &str| vault.save_folder(None, name);
    let (home, work, trips) = (folder(vault, "Home")?, folder(vault, "Work")?, folder(vault, "Trips")?);
    let mut add = |kind, title: &str, folder: &str, favorite, guarded, fields: &[(&str, FieldKind, &str)], notes: &str| {
        let fields = fields.iter().map(|(name, kind, value)| Field {
            id: String::new(),
            name: (*name).into(),
            label: String::new(),
            kind: *kind,
            value: Zeroizing::new((*value).into()),
        });
        let draft = Draft {
            id: None,
            kind,
            title: title.into(),
            folder: Some(folder.into()),
            favorite,
            guarded,
            fields: fields.collect(),
            notes: Zeroizing::new(notes.into()),
        };
        vault.save(draft)
    };
    let login = |user, password, site| [("username", Text, user), ("password", Secret, password), ("website", Url, site)];
    let mail = add(
        Kind::Login,
        "Luna Mail",
        &home,
        true,
        false,
        &login("ana@example.com", "Marea-Cobre-71", "mail.example.com"),
        "The backup address is luna@example.com",
    )?;
    add(Kind::Login, "Río Bank", &home, true, true, &login("ana.demo", "vT9#kLm2!qRz4w", "bank.example.com"), "")?;
    add(Kind::Login, "Nimbo Drive", &work, false, false, &login("ana@example.com", "p7&Wx!4nQe8sTb", "drive.example.com"), "")?;
    add(Kind::Login, "Faro Energy", &home, false, false, &login("ana-demo", "faro123", "energy.example.com"), "")?;
    add(Kind::Login, "Vela Air", &trips, false, false, &login("ana@example.com", "Brisa_44_Lince_Azul", "air.example.com"), "")?;
    add(
        Kind::Login,
        "Costa Hotels",
        &trips,
        false,
        false,
        &login("ana@example.com", "Brisa_44_Lince_Azul", "hotels.example.com"),
        "",
    )?;
    let card = [
        ("holder", Text, "Ana Demo"),
        ("number", Secret, "0000 0000 0000 1234"),
        ("expires", Text, "08/29"),
        ("code", Secret, "000"),
        ("pin", Secret, "0000"),
    ];
    add(Kind::Card, "Blue card", &home, true, false, &card, "")?;
    add(
        Kind::Bank,
        "Savings",
        &home,
        false,
        false,
        &[("bank", Text, "Río Bank"), ("holder", Text, "Ana Demo"), ("account", Secret, "0000001234")],
        "",
    )?;
    add(
        Kind::Wifi,
        "Home Wi-Fi",
        &home,
        false,
        false,
        &[("network", Text, "Casa Demo"), ("password", Secret, "lluvia-tren-verde-luz"), ("security", Text, "WPA3")],
        "",
    )?;
    add(Kind::Note, "Garage code", &home, false, false, &[], "0000, then the green key.\n\nThe spare one is in the blue box.")?;
    add(Kind::Note, "Recovery codes", &work, false, true, &[], "DEMO-1111\nDEMO-2222\nDEMO-3333")?;
    add(
        Kind::Identity,
        "Ana Demo",
        &home,
        false,
        false,
        &[
            ("name", Text, "Ana Demo"),
            ("email", Text, "ana@example.com"),
            ("phone", Text, "555 0100"),
            ("address", Long, "1 Fictional Street\nExample City"),
        ],
        "",
    )?;
    add(
        Kind::Document,
        "Passport",
        &trips,
        false,
        false,
        &[
            ("name", Text, "Ana Demo"),
            ("number", Secret, "X0000000"),
            ("country", Text, "Example"),
            ("expires", Text, "2031-03-31"),
        ],
        "",
    )?;
    add(
        Kind::License,
        "Pixel Editor",
        &work,
        false,
        false,
        &[("product", Text, "Pixel Editor 4"), ("key", Secret, "DEMO-AAAA-BBBB-CCCC"), ("email", Text, "ana@example.com")],
        "",
    )?;
    add(
        Kind::Server,
        "Test server",
        &work,
        false,
        false,
        &[("host", Text, "server.example.com"), ("username", Text, "demo"), ("password", Secret, "K4!pLz9@wQx2Vn")],
        "",
    )?;
    // Something in the history.
    let mut draft = vault.edit(&mail)?;
    draft.fields[1].value = Zeroizing::new("Marea-Cobre-71-Nogal".into());
    vault.save(draft)?;
    vault.add_file(&mail, "recovery-codes.txt", b"DEMO-1111\nDEMO-2222\n")?;
    vault.lock();
    Ok(())
}
