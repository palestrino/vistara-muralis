import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// NASA Astronomy Picture of the Day (APOD).
/// GET https://api.nasa.gov/planetary/apod?api_key=<chave>&date=YYYY-MM-DD
/// GET https://api.nasa.gov/planetary/apod?api_key=<chave>&start_date=…&end_date=…
/// Sem chave própria usa-se `DEMO_KEY` (gratuita, limitada a 30 req/hora
/// e 50/dia por IP — por isso a chave própria é recomendada).
/// Só `media_type == "image"` entra; vídeos são descartados.
class NasaService {
  static const String _base = 'https://api.nasa.gov/planetary/apod';
  final http.Client _client;

  NasaService({http.Client? client}) : _client = client ?? http.Client();

  /// A foto de um dia (formato YYYY-MM-DD). Devolve null se nesse dia
  /// a APOD for vídeo ou a requisição falhar.
  Future<Wallpaper?> fetchForDate({
    required String apiKey,
    required DateTime date,
  }) async {
    final day = _isoDate(date);
    final uri = Uri.parse(_base).replace(queryParameters: {
      'api_key': apiKey,
      'date': day,
    });
    final resp = await _client.get(
      uri,
      headers: {'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode != 200) return null;
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    return _toWallpaper(data);
  }

  /// A foto de hoje. Se a APOD de hoje for vídeo, volta um dia por vez
  /// (até 3 dias) até achar uma imagem.
  Future<Wallpaper?> fetchToday({required String apiKey}) async {
    var date = DateTime.now();
    for (var i = 0; i < 3; i++) {
      final item = await fetchForDate(apiKey: apiKey, date: date);
      if (item != null) return item;
      date = date.subtract(const Duration(days: 1));
    }
    return null;
  }

  /// As fotos mais recentes: usa `start_date`/`end_date` (intervalo de
  /// datas) em vez de `count`, porque `count=N` devolve N imagens
  /// aleatórias, não as mais recentes. A mais recente vem primeiro.
  Future<List<Wallpaper>> fetchRecent({
    required String apiKey,
    int days = 7,
  }) async {
    final end = DateTime.now();
    final start = end.subtract(Duration(days: days - 1));
    final uri = Uri.parse(_base).replace(queryParameters: {
      'api_key': apiKey,
      'start_date': _isoDate(start),
      'end_date': _isoDate(end),
    });
    final resp = await _client.get(
      uri,
      headers: {'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode != 200) {
      throw Exception('NASA APOD HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as List<dynamic>;
    final items = data
        .map((raw) => _toWallpaper(raw as Map<String, dynamic>))
        .whereType<Wallpaper>()
        .toList();
    // A API devolve em ordem crescente de data; inverte para a mais
    // recente primeiro.
    return items.reversed.toList();
  }

  /// Converte um item da APOD em Wallpaper; null se for vídeo ou
  /// se não houver URL de imagem.
  Wallpaper? _toWallpaper(Map<String, dynamic> item) {
    if ((item['media_type'] as String? ?? '') != 'image') return null;
    final url = (item['hdurl'] as String? ?? '').trim().isNotEmpty
        ? (item['hdurl'] as String).trim()
        : (item['url'] as String? ?? '').trim();
    if (url.isEmpty) return null;
    final date = (item['date'] as String? ?? '').trim();
    final title = (item['title'] as String? ?? 'NASA APOD').trim();
    final copyright = (item['copyright'] as String? ?? '').trim();
    return Wallpaper(
      id: 'nasa:$date',
      title: title,
      author: copyright.isNotEmpty ? copyright : 'NASA',
      source: 'nasa',
      sourceLabel: 'NASA APOD',
      thumbUrl: (item['url'] as String? ?? url).trim(),
      mediumUrl: (item['url'] as String? ?? url).trim(),
      fullUrl: url,
      pageUrl: 'https://apod.nasa.gov/apod/',
      tags: const ['nasa', 'apod', 'espaço'],
    );
  }

  static String _isoDate(DateTime date) =>
      date.toIso8601String().substring(0, 10);

  void dispose() => _client.close();
}
