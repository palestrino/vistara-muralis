import 'package:shared_preferences/shared_preferences.dart';
import '../models/wallpaper.dart';
import 'bing_service.dart';
import 'nasa_service.dart';
import 'wallpaper_service.dart';

/// Fonte da troca automática diária.
enum DailySource {
  bing('bing', 'Bing do dia'),
  nasa('nasa', 'NASA APOD'),
  alternate('alternar', 'Alternar (Bing / NASA)');

  final String storageValue;
  final String label;
  const DailySource(this.storageValue, this.label);

  static DailySource fromStorage(String? value) =>
      DailySource.values.firstWhere(
        (s) => s.storageValue == value,
        orElse: () => DailySource.alternate,
      );
}

/// Onde aplicar o wallpaper do dia.
enum DailyTarget {
  home('home', 'Tela inicial', WallpaperLocation.home),
  lock('lock', 'Tela de bloqueio', WallpaperLocation.lock),
  both('both', 'Ambas', WallpaperLocation.both);

  final String storageValue;
  final String label;
  final int location;
  const DailyTarget(this.storageValue, this.label, this.location);

  static DailyTarget fromStorage(String? value) =>
      DailyTarget.values.firstWhere(
        (t) => t.storageValue == value,
        orElse: () => DailyTarget.both,
      );
}

/// Configuração + estado da troca diária, em SharedPreferences.
class DailyStore {
  static const String _enabledKey = 'vistara-muralis_daily_enabled';
  static const String _sourceKey = 'vistara-muralis_daily_source';
  static const String _targetKey = 'vistara-muralis_daily_target';
  static const String _nasaKeyKey = 'vistara-muralis_nasa_api_key';
  static const String _lastDateKey = 'vistara-muralis_daily_last_date';
  static const String _lastSourceKey = 'vistara-muralis_daily_last_source';
  static const String _lastTitleKey = 'vistara-muralis_daily_last_title';

  /// Chave pública de demonstração da NASA (30 req/hora, 50/dia).
  /// Recomenda-se criar a chave própria em https://api.nasa.gov.
  static const String demoNasaKey = 'DEMO_KEY';

  static Future<bool> getEnabled() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getBool(_enabledKey) ?? false;
  }

  static Future<void> setEnabled(bool value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setBool(_enabledKey, value);
  }

  static Future<DailySource> getSource() async {
    final prefs = await SharedPreferences.getInstance();
    return DailySource.fromStorage(prefs.getString(_sourceKey));
  }

  static Future<void> setSource(DailySource source) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_sourceKey, source.storageValue);
  }

  static Future<DailyTarget> getTarget() async {
    final prefs = await SharedPreferences.getInstance();
    return DailyTarget.fromStorage(prefs.getString(_targetKey));
  }

  static Future<void> setTarget(DailyTarget target) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_targetKey, target.storageValue);
  }

  /// Chave da NASA; sem chave salva, usa a DEMO_KEY.
  static Future<String> getNasaApiKey() async {
    final prefs = await SharedPreferences.getInstance();
    final key = (prefs.getString(_nasaKeyKey) ?? '').trim();
    return key.isEmpty ? demoNasaKey : key;
  }

  static Future<void> setNasaApiKey(String value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_nasaKeyKey, value.trim());
  }

  static Future<String?> getLastDate() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(_lastDateKey);
  }

  static Future<String?> getLastSource() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(_lastSourceKey);
  }

  static Future<String?> getLastTitle() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(_lastTitleKey);
  }

  static Future<void> setLastApplied({
    required String date,
    required String source,
    required String title,
  }) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_lastDateKey, date);
    await prefs.setString(_lastSourceKey, source);
    await prefs.setString(_lastTitleKey, title);
  }
}

/// Resultado de uma tentativa de troca diária.
class DailyResult {
  final bool applied;
  final bool skipped; // já tinha trocado hoje (nada a fazer)
  final String source; // 'bing' | 'nasa' | ''
  final String title;
  final String date; // YYYY-MM-DD
  final String? error;

  const DailyResult({
    required this.applied,
    this.skipped = false,
    this.source = '',
    this.title = '',
    this.date = '',
    this.error,
  });
}

/// Troca automática diária de wallpaper (Bing do dia / NASA APOD).
///
/// `maybeApplyDaily()` só age se a troca estiver ligada E ainda não
/// tiver trocado hoje; em falha, não atualiza o estado e tenta de novo
/// na próxima verificação — nunca quebra o app.
class DailyService {
  final BingService _bing;
  final NasaService _nasa;
  final WallpaperService _wallpapers;

  DailyService({
    BingService? bing,
    NasaService? nasa,
    WallpaperService? wallpapers,
  })  : _bing = bing ?? BingService(),
        _nasa = nasa ?? NasaService(),
        _wallpapers = wallpapers ?? WallpaperService();

  /// Fonte do dia: Bing, NASA ou alternada (dia par = Bing, ímpar = NASA).
  static DailySource sourceForDay(DailySource configured, DateTime day) {
    if (configured != DailySource.alternate) return configured;
    final dayOfYear =
        day.difference(DateTime(day.year, 1, 1)).inDays + 1;
    return dayOfYear.isEven ? DailySource.bing : DailySource.nasa;
  }

  static String todayString([DateTime? day]) {
    final d = day ?? DateTime.now();
    final m = d.month.toString().padLeft(2, '0');
    final dd = d.day.toString().padLeft(2, '0');
    return '${d.year}-$m-$dd';
  }

  /// Verifica e, se for o caso, aplica o wallpaper do dia.
  /// [force] ignora o "já trocado hoje" (botão "Aplicar o de hoje agora").
  /// Devolve null quando a troca está desligada ou já foi feita hoje.
  Future<DailyResult?> maybeApplyDaily({bool force = false}) async {
    try {
      if (!await DailyStore.getEnabled()) return null;
      final today = todayString();
      if (!force && await DailyStore.getLastDate() == today) {
        return const DailyResult(applied: false, skipped: true);
      }
      final configured = await DailyStore.getSource();
      final source = sourceForDay(configured, DateTime.now());
      final target = await DailyStore.getTarget();
      final apiKey = await DailyStore.getNasaApiKey();

      Wallpaper? wallpaper;
      String usedSource = source.storageValue;
      if (source == DailySource.bing) {
        wallpaper = await _bing.fetchToday();
      } else {
        wallpaper = await _nasa.fetchToday(apiKey: apiKey);
        if (wallpaper == null) {
          // NASA do dia é vídeo ou falhou: cai para o Bing.
          wallpaper = await _bing.fetchToday();
          usedSource = 'bing';
        }
      }
      if (wallpaper == null) {
        return DailyResult(
          applied: false,
          source: usedSource,
          date: today,
          error: 'Não foi possível buscar a imagem do dia.',
        );
      }
      final ok = await _wallpapers.apply(
        wallpaper,
        devicePixelWidth: 1080,
        devicePixelHeight: 1920,
        location: target.location,
      );
      if (!ok) {
        return DailyResult(
          applied: false,
          source: usedSource,
          title: wallpaper.title,
          date: today,
          error: 'O sistema não aplicou o wallpaper.',
        );
      }
      await DailyStore.setLastApplied(
        date: today,
        source: usedSource,
        title: wallpaper.title,
      );
      return DailyResult(
        applied: true,
        source: usedSource,
        title: wallpaper.title,
        date: today,
      );
    } catch (e) {
      // Falha de rede, de API ou do plugin: registra e tenta na
      // próxima verificação, sem quebrar o app.
      return DailyResult(
        applied: false,
        date: todayString(),
        error: e.toString().replaceFirst('Exception: ', ''),
      );
    }
  }

  void dispose() {
    _bing.dispose();
    _nasa.dispose();
    _wallpapers.dispose();
  }
}
