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
    match get_json_once(client, url) {
        Ok(v) => Ok(v),
        Err(_) => {
            // Uma segunda chance para falhas transitórias: a API
            // respondeu inválido no meio de vários cliques, por ex.
            std::thread::sleep(std::time::Duration::from_millis(1000));
            get_json_once(client, url)
        }
    }
}

fn get_json_once(client: &reqwest::blocking::Client, url: &str) -> Result<Value, String> {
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

/// A API do APOD às vezes devolve um placeholder no lugar da foto:
/// título "NASA Science" e a URL do logo da NASA
/// (`.../nasa-logo@2x.png`). Um logo de 121x102 não é wallpaper:
/// descarta o item. Visto ao vivo em 2026-11-30 (os 7 dias vieram
/// assim, todos idênticos).
fn is_apod_placeholder(it: &Value) -> bool {
    let url = it.get("url").and_then(|x| x.as_str()).unwrap_or("");
    let hd = it.get("hdurl").and_then(|x| x.as_str()).unwrap_or("");
    url.contains("nasa-logo") || hd.contains("nasa-logo")
}

/// Converte um item da API APOD da NASA em WallpaperItem.
/// Retorna None quando não é imagem (ex.: vídeo do dia) ou quando é
/// o placeholder do logo da NASA.
fn parse_apod_item(it: &Value) -> Option<WallpaperItem> {
    let media_type = it.get("media_type").and_then(|x| x.as_str()).unwrap_or("");
    if media_type != "image" {
        return None;
    }
    if is_apod_placeholder(it) {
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

/// Dias desde 1970-01-01 -> (ano, mês, dia). Algoritmo civil de
/// Howard Hinnant, sem depender de chrono (que o projeto não tem).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn ymd_string(y: i64, m: u32, d: u32) -> String {
    format!("{y:04}-{m:02}-{d:02}")
}

/// (início, fim) dos últimos 7 dias, em "AAAA-MM-DD".
fn last_7d_range() -> (String, String) {
    let now_days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86400) as i64)
        .unwrap_or(0);
    let (ey, em, ed) = civil_from_days(now_days);
    let (sy, sm, sd) = civil_from_days(now_days - 6);
    (ymd_string(sy, sm, sd), ymd_string(ey, em, ed))
}

/// Converte o array do APOD em itens, descartando vídeos, placeholders
/// do logo e duplicatas (a API já devolveu 7 cópias idênticas do logo).
/// Retorna (itens, placeholders descartados).
fn apod_items_from_json(v: &Value) -> (Vec<WallpaperItem>, usize) {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut placeholders = 0;
    if let Some(arr) = v.as_array() {
        for it in arr {
            if is_apod_placeholder(it) {
                placeholders += 1;
                continue;
            }
            if let Some(item) = parse_apod_item(it) {
                if seen.insert(item.full_url.clone()) {
                    out.push(item);
                }
            }
        }
    }
    (out, placeholders)
}

/// Últimas 7 imagens do APOD (por data, não por `count`: o `count`
/// devolve 7 aleatórias e, quando a API está degradada, 7 cópias do
/// placeholder). Só entram imagens; vídeos do dia são descartados.
pub fn fetch_nasa_recent(api_key: &str) -> Result<Vec<WallpaperItem>, String> {
    let client = http_client();
    let (start, end) = last_7d_range();
    let url = format!(
        "https://api.nasa.gov/planetary/apod?api_key={}&start_date={start}&end_date={end}",
        url_encode(&nasa_key(api_key))
    );
    let v = get_json(&client, &url)?;
    let (items, placeholders) = apod_items_from_json(&v);
    if items.is_empty() && placeholders > 0 {
        return Err(
            "a API da NASA só devolveu placeholders (logo) hoje — tente de novo mais tarde"
                .to_string(),
        );
    }
    Ok(items)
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn apod_item(title: &str, url: &str, media: &str, date: &str) -> Value {
        json!({
            "media_type": media,
            "date": date,
            "title": title,
            "url": url,
            "hdurl": url,
        })
    }

    #[test]
    fn parse_apod_descarta_placeholder_do_logo() {
        let it = apod_item(
            "NASA Science",
            "https://science.nasa.gov/wp-content/themes/nasa-child/assets/images/nasa-logo@2x.png",
            "image",
            "2026-11-30",
        );
        assert!(is_apod_placeholder(&it));
        assert!(parse_apod_item(&it).is_none());
    }

    #[test]
    fn parse_apod_aceita_foto_real_e_descarta_video() {
        let foto = apod_item(
            "The Horsehead Nebula",
            "https://apod.nasa.gov/apod/image/2611/horsehead.jpg",
            "image",
            "2026-11-29",
        );
        let item = parse_apod_item(&foto).expect("foto real deve virar item");
        assert_eq!(item.title, "The Horsehead Nebula");
        assert_eq!(item.full_url, "https://apod.nasa.gov/apod/image/2611/horsehead.jpg");

        let video = apod_item(
            "A Tour of the Moon",
            "https://www.youtube.com/embed/xyz",
            "video",
            "2026-11-28",
        );
        assert!(parse_apod_item(&video).is_none());
    }

    #[test]
    fn apod_items_descarta_placeholders_e_duplicatas() {
        let logo = apod_item(
            "NASA Science",
            "https://science.nasa.gov/wp-content/themes/nasa-child/assets/images/nasa-logo@2x.png",
            "image",
            "2026-11-30",
        );
        let foto = apod_item(
            "The Horsehead Nebula",
            "https://apod.nasa.gov/apod/image/2611/horsehead.jpg",
            "image",
            "2026-11-29",
        );
        // 7 cópias do logo + a mesma foto 2 vezes.
        let mut arr = vec![logo.clone(); 7];
        arr.push(foto.clone());
        arr.push(foto.clone());
        let v = Value::Array(arr);
        let (items, placeholders) = apod_items_from_json(&v);
        assert_eq!(placeholders, 7);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "The Horsehead Nebula");
    }

    #[test]
    fn civil_from_days_datas_conhecidas() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        // Verificado com `date -d 2026-11-30 +%s` / 86400 = 20787.
        assert_eq!(civil_from_days(20787), (2026, 11, 30));
        assert_eq!(civil_from_days(20781), (2026, 11, 24));
        assert_eq!(ymd_string(2026, 11, 30), "2026-11-30");
        assert_eq!(ymd_string(2026, 1, 5), "2026-01-05");
    }
}
