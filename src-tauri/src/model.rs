//! What the vault keeps. Values are erased from memory when dropped, and nothing here can be
//! printed: these types have no `Debug` on purpose.

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub type Secret = Zeroizing<String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Login,
    Note,
    Card,
    Bank,
    Identity,
    Wifi,
    License,
    Server,
    Document,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    /// Hidden until the user asks.
    Secret,
    Url,
    /// Several lines.
    Long,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub id: String,
    /// Known fields, such as `password`. Empty in those that the user adds.
    #[serde(default)]
    pub name: String,
    /// What the user called it.
    #[serde(default)]
    pub label: String,
    pub kind: FieldKind,
    pub value: Secret,
}

/// A value that a hidden field had before.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Old {
    /// What the field was called, because it may be gone.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub label: String,
    pub field: String,
    pub value: Secret,
    pub until: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Attachment {
    /// Also the name of the sealed file.
    pub id: String,
    pub name: String,
    pub size: u64,
    pub key: Secret,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub folder: Option<String>,
    pub favorite: bool,
    /// Asks for the master password again before showing what it hides.
    pub guarded: bool,
    pub fields: Vec<Field>,
    pub notes: Secret,
    pub created: i64,
    pub updated: i64,
    /// Last change of the password.
    pub renewed: i64,
    pub deleted: Option<i64>,
    #[serde(default)]
    pub old: Vec<Old>,
    #[serde(default)]
    pub files: Vec<Attachment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
}

/// Everything, as it is sealed.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Contents {
    pub items: Vec<Item>,
    pub folders: Vec<Folder>,
}

/// What the interface sends to create or change an item.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub id: Option<String>,
    pub kind: Kind,
    pub title: String,
    pub folder: Option<String>,
    pub favorite: bool,
    pub guarded: bool,
    pub fields: Vec<Field>,
    pub notes: Secret,
}

/// A line of the list. Without secrets.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub subtitle: String,
    pub folder: Option<String>,
    pub favorite: bool,
    pub guarded: bool,
    pub updated: i64,
    pub deleted: Option<i64>,
}

#[derive(Serialize)]
pub struct ShownField {
    pub id: String,
    pub name: String,
    pub label: String,
    pub kind: FieldKind,
    /// `None` while it is hidden.
    pub value: Option<Secret>,
}

#[derive(Serialize)]
pub struct ShownFile {
    pub id: String,
    pub name: String,
    pub size: u64,
}

#[derive(Serialize)]
pub struct ShownOld {
    pub name: String,
    pub label: String,
    pub field: String,
    pub until: i64,
}

/// An item to read. What is hidden is asked for apart.
#[derive(Serialize)]
pub struct Shown {
    pub row: Row,
    pub fields: Vec<ShownField>,
    pub notes: Option<Secret>,
    pub created: i64,
    pub renewed: i64,
    pub old: Vec<ShownOld>,
    pub files: Vec<ShownFile>,
    /// From 0 to 4, if it has a password.
    pub strength: Option<u8>,
    /// Others with the same password.
    pub reused: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "id")]
pub enum Place {
    All,
    Favorites,
    Kind(Kind),
    Folder(String),
    Deleted,
}

#[derive(Serialize)]
pub struct View {
    pub rows: Vec<Row>,
    pub folders: Vec<Folder>,
    pub counts: std::collections::BTreeMap<String, usize>,
}

#[derive(Serialize)]
pub struct Report {
    pub total: usize,
    pub weak: Vec<Row>,
    pub reused: Vec<Vec<Row>>,
    pub old: Vec<Row>,
}

impl Old {
    pub fn of(field: &Field, until: i64) -> Self {
        let Field { id, name, label, value, .. } = field.clone();
        Self { field: id, name, label, value, until }
    }
}

impl Item {
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    pub fn password(&self) -> Option<&str> {
        self.field("password").map(|field| field.value.as_str()).filter(|value| !value.is_empty())
    }

    pub fn row(&self) -> Row {
        // The first thing that can be seen tells two items apart.
        let shown = |field: &&Field| matches!(field.kind, FieldKind::Text | FieldKind::Url) && !field.value.is_empty();
        let subtitle = self.fields.iter().find(shown).map(|field| field.value.to_string()).unwrap_or_default();
        Row {
            id: self.id.clone(),
            kind: self.kind,
            title: self.title.clone(),
            subtitle,
            folder: self.folder.clone(),
            favorite: self.favorite,
            guarded: self.guarded,
            updated: self.updated,
            deleted: self.deleted,
        }
    }
}
