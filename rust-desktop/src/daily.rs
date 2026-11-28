//! Troca automática diária de wallpaper (Bing do dia / NASA APOD).
//!
//! Como funciona:
//! - Se `daily_enabled` estiver ligado e a última troca não foi hoje,
//!   busca a imagem do dia da fonte configurada, baixa em
//!   `~/Pictures/Vistara Muralis/daily/` e aplica via `apply.rs`.
//! - Fonte "Alternar": dia par do mês = Bing, dia ímpar = NASA.
//! - Se o APOD do dia for vídeo, tenta o APOD de ontem e, se também
//!   for vídeo, cai para o Bing do dia.
//! - Falhas NUNCA quebram o app: só ficam registradas em
//!   `DailyState.last_error` (mostrado em Configurações) e a troca é
//!   tentada de novo na próxima verificação.
//! - A troca só acontece enquanto o app está aberto: verificação na
//!   abertura + re-checagem a cada 60 minutos (ver `main.rs`).
//!   Para trocar com o app fechado, agende o app com `--daily-once`
//!   no Agendador de Tarefas (Windows) ou systemd timer (Linux).

use crate::apply;
use crate::models::{DailySource, Settings, WallpaperItem};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Estado persistido em `~/.config/vistara-muralis/daily_state.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DailyState {
    /// Data (YYYY-MM-DD) da última troca aplicada com sucesso.
    pub last_date: String,
    /// Fonte usada na última troca ("Bing do dia" / "NASA APOD").
    pub last_source: String,
    pub last_title: String,
    pub last_url: String,
    /// Mensagem da última tentativa que falhou, se houver.
    pub last_error: Option<String>,
}

impl DailyState {
    pub fn path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("vistara-muralis").join("daily_state.json")
    }

    pub fn load() -> DailyState {
        let p = Self::path();
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Ok(s) = serde_json::from_str::<DailyState>(&text) {
                return s;
            }
        }
        DailyState::default()
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&p, text);
        }
    }
}

/// Resultado de uma tentativa de troca diária.
pub struct DailyOutcome {
    pub applied: bool,
    pub message: String,
}

// ------------------------------------------------------------- datas (std) ---

/// Dias desde 1970-01-01 (UTC).
fn days_since_epoch() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs.div_euclid(86_400)
}

/// Converte dias desde a época em (ano, mês, dia) — algoritmo civil
/// de Howard Hinnant, sem depender de chrono.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Hoje, em UTC, no formato YYYY-MM-DD.
pub fn today_string() -> String {
    format_date(days_since_epoch())
}

/// Ontem, em UTC, no formato YYYY-MM-DD.
pub fn yesterday_string() -> String {
    format_date(days_since_epoch() - 1)
}

/// Dia do mês de hoje (1..=31).
pub fn today_day_of_month() -> u32 {
    civil_from_days(days_since_epoch()).2
}

// -------------------------------------------------------------- a troca ---

/// Qual fonte vale hoje, resolvendo "Alternar" pela paridade do dia:
/// dia par do mês = Bing, dia ímpar = NASA.
pub fn source_for_today(settings: &Settings) -> DailySource {
    match settings.daily_source {
        DailySource::Alternate => {
            if today_day_of_month() % 2 == 0 {
                DailySource::Bing
            } else {
                DailySource::Nasa
            }
        }
        other => other,
    }
}

/// Busca a imagem do dia da fonte dada. Para a NASA, se o APOD de hoje
/// for vídeo, tenta ontem e, se também for vídeo, cai para o Bing.
fn fetch_daily_item(settings: &Settings, source: DailySource) -> Result<WallpaperItem, String> {
    match source {
        DailySource::Bing => crate::sources::fetch_bing_today(),
        DailySource::Nasa => {
            let key = &settings.nasa_api_key;
            let today = today_string();
            let items = crate::sources::fetch_nasa_date(key, &today)?;
            if let Some(item) = items.into_iter().next() {
                return Ok(item);
            }
            // Hoje é vídeo: tenta ontem.
            let yesterday = yesterday_string();
            let items = crate::sources::fetch_nasa_date(key, &yesterday)?;
            if let Some(item) = items.into_iter().next() {
                return Ok(item);
            }
            // Ontem também era vídeo: cai para o Bing do dia.
            crate::sources::fetch_bing_today()
                .map_err(|e| format!("APOD de hoje e de ontem são vídeos e o Bing falhou: {e}"))
        }
        DailySource::Alternate => {
            // Não deve chegar aqui (source_for_today resolve), mas resolve
            // por segurança em vez de falhar.
            fetch_daily_item(settings, source_for_today(settings))
        }
    }
}

/// Baixa a imagem do dia e aplica. Atualiza o estado em caso de sucesso;
/// em falha, registra o erro no estado e devolve a mensagem.
fn do_apply(settings: &Settings, state: &mut DailyState) -> DailyOutcome {
    let today = today_string();
    let source = source_for_today(settings);
    let source_label = match source {
        DailySource::Bing => "Bing do dia",
        DailySource::Nasa => "NASA APOD",
        DailySource::Alternate => unreachable!(),
    };
    let item = match fetch_daily_item(settings, source) {
        Ok(item) => item,
        Err(e) => {
            let msg = format!("Troca automática falhou ao buscar {source_label}: {e}");
            state.last_error = Some(msg.clone());
            state.save();
            return DailyOutcome { applied: false, message: msg };
        }
    };
    let daily_dir = PathBuf::from(settings.download_dir.clone()).join("daily");
    let path = match crate::sources::download_full(&item, &daily_dir) {
        Ok(p) => p,
        Err(e) => {
            let msg = format!("Troca automática falhou ao baixar {}: {e}", item.display_title());
            state.last_error = Some(msg.clone());
            state.save();
            return DailyOutcome { applied: false, message: msg };
        }
    };
    match apply::apply_wallpaper(&path) {
        Ok(via) => {
            state.last_date = today.clone();
            state.last_source = source_label.to_string();
            state.last_title = item.display_title();
            state.last_url = item.full_url.clone();
            state.last_error = None;
            state.save();
            DailyOutcome {
                applied: true,
                message: format!(
                    "✓ Papel de parede de hoje aplicado ({source_label} — {}), via {via}.",
                    state.last_title
                ),
            }
        }
        Err(e) => {
            let msg = format!("Troca automática falhou ao aplicar {}: {e}", item.display_title());
            state.last_error = Some(msg.clone());
            state.save();
            DailyOutcome { applied: false, message: msg }
        }
    }
}

/// Verifica e aplica a troca do dia, se habilitada e ainda não feita hoje.
/// Nunca lança erro para fora: falhas viram mensagem no `DailyOutcome`.
pub fn maybe_apply_daily(settings: &Settings, state: &mut DailyState) -> DailyOutcome {
    if !settings.daily_enabled {
        return DailyOutcome {
            applied: false,
            message: "Troca automática desligada.".into(),
        };
    }
    let today = today_string();
    if state.last_date == today {
        return DailyOutcome {
            applied: false,
            message: format!(
                "Papel de parede de hoje já aplicado ({} — {}).",
                state.last_source, state.last_title
            ),
        };
    }
    do_apply(settings, state)
}

/// Força a aplicação da imagem de hoje, mesmo que já tenha sido
/// aplicada (botão "Aplicar o de hoje agora").
pub fn apply_today_now(settings: &Settings, state: &mut DailyState) -> DailyOutcome {
    if !settings.daily_enabled {
        // O botão só faz sentido com a troca ligada; liga implicitamente
        // para esta aplicação, mas não altera a configuração salva.
        let mut forced = settings.clone();
        forced.daily_enabled = true;
        return do_apply(&forced, state);
    }
    do_apply(settings, state)
}
