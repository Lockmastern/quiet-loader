//! Reads export addresses from the Mono DLL on disk.
use object::read::pe::{ExportTarget, PeFile64};
use std::collections::HashMap;

/// Returns the RVA of every requested export, or the names that are missing.
pub fn resolve(dll: &[u8], names: &[&str]) -> Result<HashMap<String, u32>, String> {
    let pe = PeFile64::parse(dll).map_err(|e| format!("not a 64-bit DLL: {e}"))?;
    let table = pe
        .export_table()
        .map_err(|e| e.to_string())?
        .ok_or("the DLL has no exports")?;
    let mut found = HashMap::new();
    for export in table.exports().map_err(|e| e.to_string())? {
        let Some(name) = export.name.and_then(|n| std::str::from_utf8(n).ok()) else {
            continue;
        };
        if let (true, ExportTarget::Address(rva)) = (names.contains(&name), export.target) {
            found.insert(name.to_owned(), rva);
        }
    }
    let missing: Vec<_> = names.iter().filter(|n| !found.contains_key(**n)).copied().collect();
    if missing.is_empty() {
        Ok(found)
    } else {
        Err(format!("missing exports: {}", missing.join(", ")))
    }
}
