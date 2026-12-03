#[cfg(feature = "parts")]
use super::SdkError;

#[cfg(feature = "parts")]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtherPart {
  pub inner_path: Box<str>,
  pub part_content: Box<[u8]>,
}

pub fn resolve_zip_file_path(path: &str) -> String {
  let mut stack = Vec::new();

  for component in path.split('/') {
    match component {
      "" | "." => {}
      ".." => {
        stack.pop();
      }
      _ => {
        stack.push(component);
      }
    }
  }
  stack.join("/")
}

#[cfg(feature = "parts")]
pub fn zip_parent_dirs(path: &str) -> Vec<String> {
  let mut dirs = Vec::new();
  let mut current = String::new();

  for component in path.split('/').filter(|component| !component.is_empty()) {
    if !current.is_empty() {
      current.push('/');
    }
    current.push_str(component);
    current.push('/');
    dirs.push(current.clone());
    current.pop();
  }

  dirs.pop();
  dirs
}

#[inline]
pub fn zip_parent_dir(path: &str) -> String {
  match path.rfind('/') {
    Some(index) => path[..index + 1].to_string(),
    None => String::new(),
  }
}

#[inline]
pub fn resolve_zip_child_path(base_dir: &str, target: &str) -> String {
  if target.starts_with('/') {
    resolve_zip_file_path(target)
  } else {
    resolve_zip_file_path(&format!("{base_dir}{target}"))
  }
}

#[cfg(feature = "parts")]
fn zip_entry_index<R: std::io::Read + std::io::Seek>(
  archive: &zip::ZipArchive<R>,
  path: &str,
) -> Option<usize> {
  archive.index_for_name(path).or_else(|| {
    archive
      .file_names()
      .position(|name| name.is_ok_and(|name| name.eq_ignore_ascii_case(path)))
  })
}

#[cfg(feature = "parts")]
pub fn read_zip_data<R: std::io::Read + std::io::Seek>(
  archive: &mut zip::ZipArchive<R>,
  path: &str,
) -> Result<Vec<u8>, SdkError> {
  use std::io::Read;

  let normalized_path = resolve_zip_file_path(path);
  let index =
    zip_entry_index(archive, &normalized_path).ok_or(zip::result::ZipError::FileNotFound)?;
  let mut zip_entry = archive.by_index(index)?;
  let mut data = Vec::with_capacity(zip_entry.size() as usize);
  zip_entry.read_to_end(&mut data)?;
  Ok(data)
}

#[cfg(feature = "parts")]
pub fn read_other_zip_parts<R: std::io::Read + std::io::Seek>(
  archive: &mut zip::ZipArchive<R>,
  entry_set: &std::collections::HashSet<String>,
) -> Result<Vec<OtherPart>, SdkError> {
  use std::io::Read;

  let loaded_indices: std::collections::HashSet<_> = entry_set
    .iter()
    .filter_map(|path| zip_entry_index(archive, path))
    .collect();
  let mut parts = Vec::new();

  for index in 0..archive.len() {
    if loaded_indices.contains(&index) {
      continue;
    }
    let mut zip_entry = archive.by_index(index)?;
    if zip_entry.is_dir() {
      continue;
    }

    let inner_path = resolve_zip_file_path(&zip_entry.name()?);
    if entry_set.contains(&inner_path) {
      continue;
    }

    let mut part_content = Vec::with_capacity(zip_entry.size() as usize);
    zip_entry.read_to_end(&mut part_content)?;
    parts.push(OtherPart {
      inner_path: inner_path.into_boxed_str(),
      part_content: part_content.into_boxed_slice(),
    });
  }

  Ok(parts)
}

#[cfg(feature = "parts")]
pub fn load_zip_parts<R, T, F>(
  _current_dir: &str,
  child_paths: Vec<String>,
  archive: &mut zip::ZipArchive<R>,
  mut load: F,
) -> Result<Vec<T>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  let mut parts = Vec::with_capacity(child_paths.len());

  for child_path in child_paths {
    parts.push(load(&child_path, archive)?);
  }

  Ok(parts)
}

#[cfg(feature = "parts")]
pub fn load_zip_parts_with_context<R, T, C, F>(
  _current_dir: &str,
  child_paths: Vec<String>,
  child_contexts: Vec<C>,
  child_api_name: &str,
  archive: &mut zip::ZipArchive<R>,
  mut load: F,
) -> Result<Vec<T>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, C, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  if child_paths.len() != child_contexts.len() {
    return Err(SdkError::CommonError(format!(
      "mismatched child contexts for {}",
      child_api_name
    )));
  }

  let mut parts = Vec::with_capacity(child_paths.len());

  for (child_path, child_context) in child_paths.into_iter().zip(child_contexts) {
    parts.push(load(&child_path, child_context, archive)?);
  }

  Ok(parts)
}

#[cfg(feature = "parts")]
pub fn load_optional_zip_part<R, T, F>(
  current_dir: &str,
  child_paths: Vec<String>,
  archive: &mut zip::ZipArchive<R>,
  mut load: F,
) -> Result<Option<Box<T>>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  match child_paths.as_slice() {
    [] => Ok(None),
    [child_path] => match load(child_path, archive) {
      Err(SdkError::ZipError(zip::result::ZipError::FileNotFound))
        if zip_entry_index(archive, &resolve_zip_child_path(current_dir, child_path)).is_none() =>
      {
        Ok(None)
      }
      result => result.map(|part| Some(Box::new(part))),
    },
    _ => Err(SdkError::CommonError(
      "multiple child paths for optional part".to_string(),
    )),
  }
}

#[cfg(feature = "parts")]
pub fn load_optional_zip_part_with_context<R, T, C, F>(
  current_dir: &str,
  child_paths: Vec<String>,
  child_contexts: Vec<C>,
  child_api_name: &str,
  archive: &mut zip::ZipArchive<R>,
  mut load: F,
) -> Result<Option<Box<T>>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, C, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  if child_paths.len() != child_contexts.len() {
    return Err(SdkError::CommonError(format!(
      "mismatched child contexts for {}",
      child_api_name
    )));
  }

  let mut child_contexts = child_contexts.into_iter();
  load_optional_zip_part(current_dir, child_paths, archive, |child_path, archive| {
    load(child_path, child_contexts.next().unwrap(), archive)
  })
}

#[cfg(feature = "parts")]
pub fn load_required_zip_part<R, T, F>(
  current_dir: &str,
  child_paths: Vec<String>,
  child_api_name: &str,
  archive: &mut zip::ZipArchive<R>,
  load: F,
) -> Result<Box<T>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  load_optional_zip_part(current_dir, child_paths, archive, load)?
    .ok_or_else(|| SdkError::CommonError(child_api_name.to_string()))
}

#[cfg(feature = "parts")]
pub fn load_required_zip_part_with_context<R, T, C, F>(
  current_dir: &str,
  child_paths: Vec<String>,
  child_contexts: Vec<C>,
  child_api_name: &str,
  archive: &mut zip::ZipArchive<R>,
  load: F,
) -> Result<Box<T>, SdkError>
where
  R: std::io::Read + std::io::Seek,
  F: FnMut(&str, C, &mut zip::ZipArchive<R>) -> Result<T, SdkError>,
{
  load_optional_zip_part_with_context(
    current_dir,
    child_paths,
    child_contexts,
    child_api_name,
    archive,
    load,
  )?
  .ok_or_else(|| SdkError::CommonError(child_api_name.to_string()))
}

#[cfg(feature = "parts")]
pub fn save_zip_data<W: std::io::Write + std::io::Seek>(
  inner_path: &str,
  data: &[u8],
  zip: &mut zip::ZipWriter<W>,
  entry_set: &mut std::collections::HashSet<String>,
) -> Result<(), SdkError> {
  use std::io::Write;

  let options = zip::write::SimpleFileOptions::default()
    .compression_method(zip::CompressionMethod::Deflated)
    .unix_permissions(0o755);

  if inner_path.is_empty() {
    return Err(SdkError::CommonError("empty inner_path".to_string()));
  }

  for dir_path in zip_parent_dirs(inner_path) {
    if !entry_set.contains(&dir_path) {
      zip.add_directory(&dir_path, options)?;
      entry_set.insert(dir_path);
    }
  }

  if !entry_set.contains(inner_path) {
    zip.start_file(inner_path, options)?;
    zip.write_all(data)?;
    entry_set.insert(inner_path.to_string());
  }

  Ok(())
}

#[cfg(feature = "parts")]
pub fn save_other_zip_parts<W: std::io::Write + std::io::Seek>(
  parts: &[OtherPart],
  zip: &mut zip::ZipWriter<W>,
  entry_set: &mut std::collections::HashSet<String>,
) -> Result<(), SdkError> {
  for part in parts {
    save_zip_data(&part.inner_path, &part.part_content, zip, entry_set)?;
  }

  Ok(())
}

#[cfg(feature = "parts")]
pub fn save_zip_parts<W, T, F>(
  children: &[T],
  zip: &mut zip::ZipWriter<W>,
  entry_set: &mut std::collections::HashSet<String>,
  mut save: F,
) -> Result<(), SdkError>
where
  W: std::io::Write + std::io::Seek,
  F: FnMut(
    &T,
    &mut zip::ZipWriter<W>,
    &mut std::collections::HashSet<String>,
  ) -> Result<(), SdkError>,
{
  for child in children {
    save(child, zip, entry_set)?;
  }

  Ok(())
}

#[cfg(feature = "parts")]
pub fn save_optional_zip_part<W, T, F>(
  child: &Option<Box<T>>,
  zip: &mut zip::ZipWriter<W>,
  entry_set: &mut std::collections::HashSet<String>,
  mut save: F,
) -> Result<(), SdkError>
where
  W: std::io::Write + std::io::Seek,
  F: FnMut(
    &T,
    &mut zip::ZipWriter<W>,
    &mut std::collections::HashSet<String>,
  ) -> Result<(), SdkError>,
{
  if let Some(child) = child {
    save(child, zip, entry_set)?;
  }

  Ok(())
}

#[cfg(feature = "parts")]
pub fn save_required_zip_part<W, T, F>(
  child: &T,
  zip: &mut zip::ZipWriter<W>,
  entry_set: &mut std::collections::HashSet<String>,
  mut save: F,
) -> Result<(), SdkError>
where
  W: std::io::Write + std::io::Seek,
  F: FnMut(
    &T,
    &mut zip::ZipWriter<W>,
    &mut std::collections::HashSet<String>,
  ) -> Result<(), SdkError>,
{
  save(child, zip, entry_set)
}
