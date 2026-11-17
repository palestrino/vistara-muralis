import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Unsplash — OPCIONAL, exige API key (Access Key) do usuário.
/// Sem chave, a fonte fica desabilitada (ver [isConfigured]).
/// A chave é informada em Configurações e salva localmente;
/// nunca há chave embutida no código.
/// Docs: https://unsplash.com/documentation
class UnsplashService {
  final String? apiKey;
  final http.Client _client;

  UnsplashService({this.apiKey, http.Client? client})
      : _client = client ?? http.Client();

  bool get isConfigured => apiKey != null && apiKey!.trim().isNotEmpty;

  Future<List<Wallpaper>> search({
    String query = 'wallpaper',
    int page = 1,
    int perPage = 30,
  }) async {
    if (!isConfigured) {
      throw StateError(
        'Unsplash desabilitado: informe sua Access Key em Configurações.',
      );
    }
    final uri = Uri.parse('https://api.unsplash.com/search/photos')
        .replace(queryParameters: {
      'query': query.isEmpty ? 'wallpaper' : query,
      'per_page': perPage.toString(),
      'page': page.toString(),
      'orientation': 'portrait',
    });
    final resp = await _client.get(
      uri,
      headers: {
        'Accept': 'application/json',
        'Authorization': 'Client-ID ${apiKey!.trim()}',
      },
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode == 401 || resp.statusCode == 403) {
      throw Exception('Unsplash: chave inválida (HTTP ${resp.statusCode}).');
    }
    if (resp.statusCode != 200) {
      throw Exception('Unsplash HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final results = (data['results'] as List<dynamic>? ?? []);
    return results.map((raw) {
      final item = raw as Map<String, dynamic>;
      final urls = item['urls'] as Map<String, dynamic>? ?? {};
      final user = item['user'] as Map<String, dynamic>? ?? {};
      return Wallpaper(
        id: 'unsplash:${item['id']}',
        title: (item['alt_description'] as String?) ??
            (item['description'] as String?) ??
            'Unsplash ${item['id']}',
        author: (user['name'] as String?) ?? 'Unsplash',
        source: 'unsplash',
        sourceLabel: 'Unsplash',
        thumbUrl: (urls['small'] as String?) ?? '',
        mediumUrl: (urls['regular'] as String?) ?? '',
        // raw = original; &w= é aplicado pelo WallpaperService
        // conforme a resolução do aparelho quando necessário.
        fullUrl: (urls['raw'] as String?) ?? (urls['full'] as String? ?? ''),
        width: item['width'] as int?,
        height: item['height'] as int?,
        pageUrl: (item['links'] as Map?)?['html'] as String?,
        tags: (item['tags'] as List<dynamic>? ?? [])
            .map((t) => (t as Map<String, dynamic>)['title']?.toString() ?? '')
            .where((t) => t.isNotEmpty)
            .toList(),
      );
    }).where((w) => w.fullUrl.isNotEmpty).toList();
  }

  void dispose() => _client.close();
}
