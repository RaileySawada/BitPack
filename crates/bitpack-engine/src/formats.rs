use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub name: &'static str,
    pub list: bool,
    pub extract: bool,
    pub create: bool,
    pub update: bool,
    pub delete_entries: bool,
    pub encrypt: bool,
    pub encrypt_filenames: bool,
    pub repair: bool,
    pub split_volumes: bool,
    pub solid: bool,
    pub parallel_entries: bool,
}

pub fn registry() -> Vec<Capabilities> {
    [
        "ZIP",
        "7Z",
        "RAR",
        "TAR",
        "TAR.GZ",
        "TAR.BZ2",
        "TAR.XZ",
        "TAR.ZST",
        "TAR.LZ4",
        "GZIP",
        "Zstandard",
        "LZ4",
        "XZ",
        "BZIP2",
        "ISO",
        "CAB",
    ]
    .into_iter()
    .map(|name| Capabilities {
        name,
        list: matches!(
            name,
            "ZIP"
                | "7Z"
                | "TAR"
                | "TAR.GZ"
                | "TAR.BZ2"
                | "TAR.XZ"
                | "TAR.ZST"
                | "TAR.LZ4"
                | "GZIP"
                | "BZIP2"
                | "XZ"
                | "Zstandard"
                | "LZ4"
        ),
        extract: matches!(
            name,
            "ZIP"
                | "7Z"
                | "TAR"
                | "TAR.GZ"
                | "TAR.BZ2"
                | "TAR.XZ"
                | "TAR.ZST"
                | "TAR.LZ4"
                | "GZIP"
                | "BZIP2"
                | "XZ"
                | "Zstandard"
                | "LZ4"
        ),
        create: matches!(
            name,
            "ZIP" | "7Z" | "TAR" | "TAR.GZ" | "TAR.BZ2" | "TAR.XZ" | "TAR.ZST" | "TAR.LZ4"
        ),
        update: false,
        delete_entries: false,
        encrypt: matches!(name, "ZIP" | "7Z"),
        encrypt_filenames: name == "7Z",
        repair: false,
        split_volumes: false,
        solid: name == "7Z",
        parallel_entries: false,
    })
    .collect()
}
