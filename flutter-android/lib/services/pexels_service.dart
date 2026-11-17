import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Pexels — OPCIONAL, exige API key do usuário.
/// Sem chave, a fonte fica desabilitada (ver [isConfigured]).
/// A chave é informada em Configurações e salva localmente;
/// nunca há chave embutida no código.
/// Docs: https://www.pexels.com/api/documentation/
class PexelsService {
  final String? apiKey;
  final http.Client _client;

  PexelsService({this.apiKey, http.Client? client})
      : _client = client ?? http.Client();

  bool get isConfigured => apiKey != null && apiKey!.trim().isNotEmpty;

  Future<List<Wallpaper>> search({
    String query = 'wallpaper',
    int page = 1,
    int perPage = 30,
  }) async {
    if (!isConfigured) {
      throw StateError(
        'Pexels desabilitado: informe sua API key em Configurações.',
      );
    }
    final uri = Uri.parse('https://api.pexels.com/v1/search')
        .replace(queryParameters: {
      'query': query.isEmpty ? 'wallpaper' : query,
      'per_page': perPage.toString(),
      'page': page.toString(),
      'orientation': 'portrait',
      'size': 'large',
    });
    final resp = await _client.get(
      uri,
      headers: {
        'Accept': 'application/json',
        'Authorization': apiKey!.trim(),
      },
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode == 401 || resp.statusCode == 403) {
      throw Exception('Pexels: chave inválida (HTTP ${resp.statusCode}).');
    }
    if (resp.statusCode != 200) {
      throw Exception('Pexels HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final photos = (data['photos'] as List<dynamic>? ?? []);
    return photos.map((raw) {
      final item = raw as Map<String, dynamic>;
      final src = item['src'] as Map<String, dynamic>? ?? {};
      return Wallpaper(
        id: 'pexels:${item['id']}',
        title: (item['alt'] as String?) ?? 'Pexels ${item['id']}',
        author: (item['photographer'] as String?) ?? 'Pexels',
        source: 'pexels',
        sourceLabel: 'Pexels',
        thumbUrl: (src['medium'] as String?) ?? '',
        mediumUrl: (src['large'] as String?) ?? '',
        fullUrl: (src['original'] as String?) ?? '',
        width: item['width'] as int?,
        height: item['height'] as int?,
        pageUrl: item['url'] as String?,
      );
    }).where((w) => w.fullUrl.isNotEmpty).toList();
  }

  void dispose() => _client.close();
}
