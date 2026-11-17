import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Openverse (WordPress) — API pública, sem chave.
/// GET https://api.openverse.org/v1/images/?q=...&page_size=50
/// Retorna imagens com licença aberta; `url` é o arquivo original.
class OpenverseService {
  static const String _base = 'https://api.openverse.org/v1/images/';
  final http.Client _client;

  OpenverseService({http.Client? client}) : _client = client ?? http.Client();

  Future<List<Wallpaper>> search({
    String query = 'wallpaper',
    int page = 1,
    int pageSize = 50,
  }) async {
    final uri = Uri.parse(_base).replace(queryParameters: {
      'q': query.isEmpty ? 'wallpaper' : query,
      'page_size': pageSize.toString(),
      'page': page.toString(),
      // Apenas imagens grandes o suficiente para wallpaper.
      'size': 'large',
    });
    final resp = await _client.get(
      uri,
      headers: {'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode != 200) {
      throw Exception('Openverse HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final results = (data['results'] as List<dynamic>? ?? []);
    return results.map((raw) {
      final item = raw as Map<String, dynamic>;
      final url = item['url'] as String? ?? '';
      final thumb = item['thumbnail'] as String? ?? url;
      final tags = (item['tags'] as List<dynamic>? ?? [])
          .map((t) => (t as Map<String, dynamic>)['name']?.toString() ?? '')
          .where((t) => t.isNotEmpty)
          .toList();
      return Wallpaper(
        id: 'openverse:${item['id'] ?? url.hashCode}',
        title: (item['title'] as String? ?? 'Openverse').trim(),
        author: (item['creator'] as String? ?? 'Openverse').trim(),
        source: 'openverse',
        sourceLabel: 'Openverse',
        thumbUrl: thumb,
        mediumUrl: thumb,
        fullUrl: url,
        width: item['width'] as int?,
        height: item['height'] as int?,
        pageUrl: item['foreign_landing_url'] as String?,
        tags: tags,
      );
    }).where((w) => w.fullUrl.isNotEmpty).toList();
  }

  void dispose() => _client.close();
}
