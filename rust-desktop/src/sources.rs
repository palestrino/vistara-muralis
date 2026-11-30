//! Fontes de wallpapers — só três:
//!
//! - Wallhaven: API pública, sem chave — https://wallhaven.cc/api/v1/search
//! - Bing: imagem do dia, sem chave — https://www.bing.com/HPImageArchive.aspx
//! - NASA APOD: foto astronômica do dia — https://api.nasa.gov/planetary/apod
//!   (funciona com a DEMO_KEY, limitada; chave própria gratuita em api.nasa.gov)

use crate::models::{Settings, SourceKind, Style, WallpaperItem};
use serde_json::Value;

const UA: &str = "VistaraMuralis/1.0 (wallpaper app; contato: github.com/palestrino)";

pub fn http_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .user_agent(UA)
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .expect("não consegui criar o cliente HTTP")
}

fn get_json(client: &reqwest::blocking::Client, url: &str) -> Result<Value, String> {
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("erro de rede em {url}: {e}"))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("{url} respondeu HTTP {status}"));
    }
    resp.json::<Value>()
        .map_err(|e| format!("resposta inválida de {url}: {e}"))
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn parse_resolution(s: &str) -> (u32, u32) {
    let mut it = s.split('x');
    let w = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let h = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    (w, h)
}

// ---------------------------------------------------------------- Wallhaven ---

pub fn fetch_wallhaven(query: &str, _style: Style) -> Result<Vec<WallpaperItem>, String> {
    let client = http_client();
    let q = if query.trim().is_empty() {
        "wallpaper".to_string()
    } else {
        query.to_string()
    };
    let url = format!(
        "https://wallhaven.cc/api/v1/search?q={}&categories=111&purity=100&sorting=relevance&order=desc&page=1",
        url_encode(&q)
    );
    let v = get_json(&client, &url)?;
    let mut out = Vec::new();
    if let Some(data) = v.get("data").and_then(|d| d.as_array()) {
        for it in data {
            let id = it.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let path = it.get("path").and_then(|x| x.as_str()).unwrap_or("");
            if id.is_empty() || path.is_empty() {
                continue;
            }
            let thumb = it
                .get("thumbs")
                .and_then(|t| t.get("small"))
                .and_then(|x| x.as_str())
                .unwrap_or(path)
                .to_string();
            let (w, h) = it
                .get("resolution")
                .and_then(|x| x.as_str())
                .map(parse_resolution)
                .unwrap_or((0, 0));
            let author = it
                .get("uploader")
                .and_then(|u| u.get("username"))
                .and_then(|x| x.as_str())
                .unwrap_or("wallhaven")
                .to_string();
            let page = it
                .get("url")
                .and_then(|x| x.as_str())
                .unwrap_or("https://wallhaven.cc")
                .to_string();
            // Tags do Wallhaven (até 8), para o painel de metadados.
            let tags: Vec<String> = it
                .get("tags")
                .and_then(|t| t.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(|n| n.to_string()))
                        .take(8)
                        .collect()
                })
                .unwrap_or_default();
            out.push(WallpaperItem {
                id: format!("wallhaven:{id}"),
                title: format!("Wallhaven {id}"),
                author,
                source: SourceKind::Wallhaven,
                source_label: "Wallhaven".into(),
                thumb_url: thumb,
                // `path` é o arquivo original em resolução máxima.
                full_url: path.to_string(),
                width: w,
                height: h,
                page_url: page,
                tags,
            });
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------- Bing ---

/// Bing "imagem do dia" — API pública, sem chave.
/// `https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR`
/// Retorna as imagens do dia e dos 7 dias anteriores.
pub fn fetch_bing_daily() -> Result<Vec<WallpaperItem>, String> {
    let client = http_client();
    let url = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR";
    let v = get_json(&client, url)?;
    let mut out = Vec::new();
    if let Some(images) = v.get("images").and_then(|i| i.as_array()) {
        for it in images {
            let urlbase = it.get("urlbase").and_then(|x| x.as_str()).unwrap_or("");
            let url = it.get("url").and_then(|x| x.as_str()).unwrap_or("");
            if urlbase.is_empty() && url.is_empty() {
                continue;
            }
            // A variante UHD (3840x2160) existe na maioria dos dias, mas
            // não em todos: confirma com HEAD e cai para `url` (1920x1080).
            let (full_url, w, h) = if !urlbase.is_empty() {
                let uhd = format!("https://www.bing.com{urlbase}_UHD.jpg");
                let ok = client
                    .head(&uhd)
                    .send()
                    .map(|r| r.status().is_success())
                    .unwrap_or(false);
                if ok {
                    (uhd, 3840, 2160)
                } else {
                    (format!("https://www.bing.com{url}"), 1920, 1080)
                }
            } else {
                (format!("https://www.bing.com{url}"), 1920, 1080)
            };
            let startdate = it.get("startdate").and_then(|x| x.as_str()).unwrap_or("");
            let title = it
                .get("title")
                .and_then(|x| x.as_str())
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| {
                    it.get("copyright")
                        .and_then(|x| x.as_str())
                        .unwrap_or("Bing do dia")
                })
                .to_string();
            let date_label = format_bing_date(startdate);
            out.push(WallpaperItem {
                id: format!("bing:{startdate}"),
                title,
                author: it
                    .get("copyright")
                    .and_then(|x| x.as_str())
                    .unwrap_or("Bing")
                    .to_string(),
                source: SourceKind::Bing,
                source_label: format!("Bing do dia • {date_label}"),
                thumb_url: format!("https://www.bing.com{url}"),
                full_url,
                width: w,
                height: h,
                page_url: "https://www.bing.com".to_string(),
                tags: Vec::new(),
            });
        }
    }
    Ok(out)
}

/// "20261117" (AAAAMMDD do Bing) -> "2026-11-17".
fn format_bing_date(startdate: &str) -> String {
    if startdate.len() == 8 {
        format!(
            "{}-{}-{}",
            &startdate[0..4],
            &startdate[4..6],
            &startdate[6..8]
        )
    } else {
        startdate.to_string()
    }
}

/// A imagem do Bing de hoje (primeiro item do arquivo, idx=0).
pub fn fetch_bing_today() -> Result<WallpaperItem, String> {
    let items = fetch_bing_daily()?;
    items
        .into_iter()
        .next()
        .ok_or_else(|| "o Bing não devolveu nenhuma imagem de hoje".to_string())
}

// ------------------------------------------------------------------- NASA ---

/// Converte um item da API APOD da NASA em WallpaperItem.
/// Retorna None quando não é imagem (ex.: vídeo do dia).
fn parse_apod_item(it: &Value) -> Option<WallpaperItem> {
    let media_type = it.get("media_type").and_then(|x| x.as_str()).unwrap_or("");
    if media_type != "image" {
        return None;
    }
    let date = it.get("date").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if date.is_empty() {
        return None;
    }
    let full = it
        .get("hdurl")
        .and_then(|x| x.as_str())
        .filter(|u| !u.is_empty())
        .or_else(|| it.get("url").and_then(|x| x.as_str()))
        .unwrap_or("");
    if full.is_empty() {
        return None;
    }
    let thumb = it
        .get("url")
        .and_then(|x| x.as_str())
        .unwrap_or(full)
        .to_string();
    Some(WallpaperItem {
        id: format!("nasa:{date}"),
        title: it
            .get("title")
            .and_then(|x| x.as_str())
            .unwrap_or("NASA APOD")
            .to_string(),
        author: it
            .get("copyright")
            .and_then(|x| x.as_str())
            .unwrap_or("NASA")
            .to_string(),
        source: SourceKind::Nasa,
        source_label: format!("NASA APOD • {date}"),
        thumb_url: thumb,
        full_url: full.to_string(),
        width: 0,
        height: 0,
        page_url: "https://apod.nasa.gov/apod/astropix.html".to_string(),
        tags: Vec::new(),
    })
}

fn nasa_key(key: &str) -> String {
    let k = key.trim();
    if k.is_empty() {
        "DEMO_KEY".to_string()
    } else {
        k.to_string()
    }
}

/// Últimas 7 imagens do APOD (a API devolve em ordem aleatória com count).
/// Só entram imagens; vídeos do dia são descartados.
pub fn fetch_nasa_recent(api_key: &str) -> Result<Vec<WallpaperItem>, String> {
    let client = http_client();
    let url = format!(
        "https://api.nasa.gov/planetary/apod?api_key={}&count=7",
        url_encode(&nasa_key(api_key))
    );
    let v = get_json(&client, &url)?;
    let mut out = Vec::new();
    if let Some(arr) = v.as_array() {
        for it in arr {
            if let Some(item) = parse_apod_item(it) {
                out.push(item);
            }
        }
    }
    Ok(out)
}

/// APOD de uma data (YYYY-MM-DD). Retorna vazio quando o dia é vídeo.
pub fn fetch_nasa_date(api_key: &str, date: &str) -> Result<Vec<WallpaperItem>, String> {
    let client = http_client();
    let url = format!(
        "https://api.nasa.gov/planetary/apod?api_key={}&date={}",
        url_encode(&nasa_key(api_key)),
        url_encode(date)
    );
    let v = get_json(&client, &url)?;
    Ok(parse_apod_item(&v).into_iter().collect())
}

// ------------------------------------------------------------- Busca geral ---

/// Busca numa fonte específica (ou em todas as habilitadas, quando `source` é None).
pub fn search_source(
    source: SourceKind,
    query: &str,
    style: Style,
    settings: &Settings,
) -> Result<Vec<WallpaperItem>, String> {
    match source {
        SourceKind::Wallhaven => fetch_wallhaven(query_or_style(query, style), style),
        SourceKind::Bing => {
            // O Bing não tem busca por texto: devolve os últimos 8 dias
            // e filtra pelo termo, quando houver.
            let items = fetch_bing_daily()?;
            let q = query.trim().to_lowercase();
            if q.is_empty() {
                Ok(items)
            } else {
                Ok(items
                    .into_iter()
                    .filter(|it| {
                        it.title.to_lowercase().contains(&q)
                            || it.author.to_lowercase().contains(&q)
                    })
                    .collect())
            }
        }
        SourceKind::Nasa => fetch_nasa_recent(&settings.nasa_api_key),
    }
}

fn query_or_style<'a>(query: &'a str, style: Style) -> &'a str {
    if query.trim().is_empty() {
        style.query()
    } else {
        query
    }
}

/// "Todas as fontes": Wallhaven + Bing do dia + NASA APOD (só as
/// habilitadas). Erros de uma fonte não cancelam as outras.
pub fn search_all(
    query: &str,
    style: Style,
    settings: &Settings,
) -> (Vec<WallpaperItem>, Vec<String>) {
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for kind in SourceKind::all() {
        if !settings.source_enabled(*kind) {
            continue;
        }
        match search_source(*kind, query, style, settings) {
            Ok(mut items) => out.append(&mut items),
            Err(e) => errors.push(format!("{}: {e}", kind.label())),
        }
    }
    // Embaralha levemente por fonte para a grade não ficar em blocos:
    // intercala mantendo a ordem interna de cada fonte.
    (out, errors)
}

/// Baixa a imagem em alta qualidade e salva na pasta de download.
/// Retorna o caminho do arquivo salvo.
pub fn download_full(item: &WallpaperItem, download_dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let client = http_client();
    let resp = client
        .get(&item.full_url)
        .send()
        .map_err(|e| format!("erro ao baixar {}: {e}", item.full_url))?;
    if !resp.status().is_success() {
        return Err(format!("download respondeu HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .map_err(|e| format!("erro ao ler o download: {e}"))?;
    let _ = std::fs::create_dir_all(download_dir);
    let ext = item
        .full_url
        .split('?')
        .next()
        .unwrap_or(&item.full_url)
        .rsplit('.')
        .next()
        .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("jpg");
    let safe_id: String = item
        .id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .collect();
    let path = download_dir.join(format!("vistara-muralis-{safe_id}.{ext}"));
    std::fs::write(&path, &bytes).map_err(|e| format!("não consegui salvar em {}: {e}", path.display()))?;
    Ok(path)
}

/// Baixa bytes de uma miniatura (com cache em disco).
pub fn fetch_thumb_bytes(url: &str) -> Result<Vec<u8>, String> {
    if let Some(bytes) = crate::cache::read_cached(url) {
        return Ok(bytes);
    }
    let client = http_client();
    let resp = client
        .get(url)
        .send()
        .map_err(|e| format!("erro ao baixar miniatura: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("miniatura respondeu HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .map_err(|e| format!("erro ao ler miniatura: {e}"))?
        .to_vec();
    crate::cache::write_cached(url, &bytes);
    Ok(bytes)
}
