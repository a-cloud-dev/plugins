use acloud_core::Cloud;
use acloud_core::wiki::is_inline_image;
use acloud_office::{
    MAX_PICTURES, OfficeKind, document_pdf, documents_pdf, pdf_image_ids, plain_document,
};
use axum::response::Response;
use futures_util::StreamExt;
use laravel::prelude::*;

use crate::http::Result;
use crate::services::Office;
use crate::support::Account;
use crate::support::office as shared;
use crate::support::wiki_files as files;

const MAX_IMAGE_BYTES: i64 = 8 * 1024 * 1024;
const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

pub async fn docx(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    office: Inject<Office>,
) -> Result<Response> {
    let user = account.user.id;
    let page = cloud.wiki.page(user, id).await?;
    let json = serde_json::to_vec(&plain_document(&page.doc, &page.title))
        .map_err(laravel::Error::from)?;
    let blank = office
        .blank_bytes(user, OfficeKind::Document)
        .await
        .map_err(|error| shared::failure(&error))?;
    let source = std::env::temp_dir().join(format!("acloud-wiki-{}", laravel::str::random(12)));
    tokio::fs::write(&source, blank)
        .await
        .map_err(laravel::Error::from)?;
    let produced = office
        .save(user, OfficeKind::Document, &source, &json)
        .await;
    let _ = tokio::fs::remove_file(&source).await;
    let bytes = produced.map_err(|error| shared::failure(&error))?;

    files::download(&files::file_name(&page.title, "docx"), DOCX, bytes.file)
}

async fn page_images(
    cloud: &Cloud,
    user: i64,
    page: i64,
    wanted: &[i64],
) -> Result<Vec<(i64, Vec<u8>)>> {
    let mut images = Vec::new();
    if wanted.is_empty() {
        return Ok(images);
    }
    for found in cloud.wiki.attachments(user, page).await? {
        if !wanted.contains(&found.id)
            || !is_inline_image(&found.mime)
            || found.size > MAX_IMAGE_BYTES
        {
            continue;
        }
        let mut stream = cloud.wiki.read_attachment(&found).await?;
        let mut bytes = Vec::new();
        while let Some(chunk) = stream.next().await {
            bytes.extend_from_slice(&chunk.map_err(laravel::Error::from)?);
        }
        images.push((found.id, bytes));
    }
    Ok(images)
}

pub async fn pdf(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let page = cloud.wiki.page(account.user.id, id).await?;
    let wanted = pdf_image_ids(&page.doc);
    let images = page_images(&cloud, account.user.id, page.id, &wanted).await?;
    let title = page.title.clone();
    let bytes = tokio::task::spawn_blocking(move || document_pdf(&page.doc, &page.title, &images))
        .await
        .map_err(laravel::Error::from)?;

    files::download(&files::file_name(&title, "pdf"), "application/pdf", bytes)
}

pub async fn space_pdf(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let user = account.user.id;
    let space = cloud.wiki.space(user, id).await?;
    let pages = cloud.wiki.space_export(user, id).await?;
    let mut images = Vec::new();
    for page in &pages {
        if images.len() >= MAX_PICTURES {
            break;
        }
        let wanted = pdf_image_ids(&page.doc);
        images.extend(page_images(&cloud, user, page.id, &wanted).await?);
    }
    let bytes = tokio::task::spawn_blocking(move || {
        let entries: Vec<(&str, &serde_json::Value)> = pages
            .iter()
            .map(|page| (page.title.as_str(), &page.doc))
            .collect();
        documents_pdf(&entries, &images)
    })
    .await
    .map_err(laravel::Error::from)?;

    files::download(
        &files::file_name(&space.name, "pdf"),
        "application/pdf",
        bytes,
    )
}
