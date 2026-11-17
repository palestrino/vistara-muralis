import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Wallhaven — API pública, sem chave.
/// Docs: https://wallhaven.cc/help/api
/// GET https://wallhaven.cc/api/v1/search?q=...&purity=100&sorting=relevance
class WallhavenService {
  static const String _base = 'https://wallhaven.cc/api/v1/search';
  final http.Client _client;

  WallhavenService({http.Client? client}) : _client = client ?? http.Client();

  Future<List<Wallpaper>> search({
    String query = '',
    int page = 1,
    String sorting = 'relevance',
  }) async {
    final uri = Uri.parse(_base).replace(queryParameters: {
      if (query.isNotEmpty) 'q': query,
      'purity': '100', // SFW apenas
      'categories': '111', // general + anime + people
      'sorting': sorting,
      'order': 'desc',
      'page': page.toString(),
    });
    final resp = await _client.get(
      uri,
      headers: {'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode != 200) {
      throw Exception('Wallhaven HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final items = (data['data'] as List<dynamic>? ?? []);
    return items.map((raw) {
      final item = raw as Map<String, dynamic>;
      final thumbs = item['thumbs'] as Map<String, dynamic>? ?? {};
      final resolution = (item['resolution'] as String? ?? '').split('x');
      final width = resolution.length == 2 ? int.tryParse(resolution[0]) : null;
      final height =
          resolution.length == 2 ? int.tryParse(resolution[1]) : null;
      final tags = (item['tags'] as List<dynamic>? ?? [])
          .map((t) => (t as Map<String, dynamic>)['name']?.toString() ?? '')
          .where((t) => t.isNotEmpty)
          .toList();
      return Wallpaper(
        id: 'wallhaven:${item['id']}',
        title: tags.isNotEmpty ? tags.first : 'Wallhaven ${item['id']}',
        author: 'Wallhaven',
        source: 'wallhaven',
        sourceLabel: 'Wallhaven',
        thumbUrl: (thumbs['large'] as String?) ??
            (thumbs['original'] as String?) ??
            (item['path'] as String? ?? ''),
        mediumUrl: (thumbs['original'] as String?) ??
            (item['path'] as String? ?? ''),
        // path = imagem original em resolução máxima.
        fullUrl: item['path'] as String? ?? '',
        width: width,
        height: height,
        pageUrl: item['url'] as String?,
        tags: tags,
      );
    }).where((w) => w.fullUrl.isNotEmpty).toList();
  }

  void dispose() => _client.close();
}
