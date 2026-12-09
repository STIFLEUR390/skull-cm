use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::models::{School, SchoolPolicy};
use crate::support::tenant;

const KINDS: [&str; 3] = ["photo", "piece", "receipt"];

#[laravel::input]
#[validate(authorize(SchoolPolicy::view, route("school")))]
pub struct StoreFile {
    #[validate(required, one_of("photo", "piece", "receipt"))]
    kind: String,
    #[validate(required, file, max_kilobytes(5120))]
    file: UploadedFile,
}

/// Range le fichier sous `schools/{id}/{kind}/` : le chemin porte
/// l'établissement, donc une URL signée ne franchit pas la frontière d'école.
pub async fn store(_school: School, Valid(form): Valid<StoreFile>) -> laravel::Result<Redirect> {
    let school = tenant::require_current_school().await?;
    let extension = extension(&form.file);

    if !allowed(&form.kind, &form.file) {
        invalid!(file => "Format de fichier non accepté pour ce type de document.");
    }

    let directory = format!("schools/{}/{}", school.id, form.kind);
    let name = format!("{}.{}", laravel::str::uuid(), extension);
    let path = form.file.store_as(&directory, &name).await?;

    Ok(Redirect::to(format!(
        "/schools/{}/files/{}/{}?stored={path}",
        school.id, form.kind, name
    )))
}

/// Redirige vers une URL signée de courte durée ; le fichier n'est jamais
/// exposé par une URL publique stable.
pub async fn show(_school: School, Params((kind, name)): Params<(String, String)>) -> laravel::Result<Redirect> {
    let school = tenant::require_current_school().await?;

    if !KINDS.contains(&kind.as_str()) || name.contains('/') || name.contains("..") {
        laravel::abort!(404);
    }

    let path = format!("schools/{}/{}/{}", school.id, kind, name);

    if !storage::exists(&path).await? {
        laravel::abort!(404);
    }

    let url = storage::temporary_url(&path, 5.minutes()).await?;

    Ok(Redirect::to(url))
}

fn extension(file: &UploadedFile) -> String {
    file.extension()
        .map(|extension| extension.to_lowercase())
        .unwrap_or_else(|| "bin".to_string())
}

fn allowed(kind: &str, file: &UploadedFile) -> bool {
    let is_image = file
        .content_type()
        .is_some_and(|content_type| content_type.starts_with("image/"));
    let is_pdf = file
        .content_type()
        .is_some_and(|content_type| content_type == "application/pdf");

    match kind {
        "photo" => is_image,
        _ => is_image || is_pdf,
    }
}
