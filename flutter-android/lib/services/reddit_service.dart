import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Reddit — JSON público, sem chave, com User-Agent próprio.
/// GET https://www.reddit.com/r/<sub>/hot.json (idem top/new/search)
/// Filtro só-imagens: i.redd.it, preview.redditmedia, ou extensão
/// jpg/jpeg/png/webp (gif é aceito como imagem; vídeos são descartados).
class RedditService {
  static const String userAgent = 'VistaraMuralis/1.0 (Android; wallpaper app)';
  final http.Client _client;

  RedditService({http.Client? client}) : _client = client ?? http.Client();

  static const List<String> defaultSubreddits = [
    'wallpapers',
    'wallpaper',
    'EarthPorn',
    'Animewallpaper',
    'MobileWallpaper',
    'amoledbackgrounds',
    'DesktopWallpaper',
    'wallpapers4k',
  ];

  static bool isImageUrl(String url) {
    final lower = url.toLowerCase().split('?').first;
    if (lower.contains('i.redd.it') || lower.contains('preview.redd.it')) {
      return true;
    }
    return lower.endsWith('.jpg') ||
        lower.endsWith('.jpeg') ||
        lower.endsWith('.png') ||
        lower.endsWith('.webp') ||
        lower.endsWith('.gif');
  }

  Future<List<Wallpaper>> fetchSubreddit({
    required String subreddit,
    String sort = 'hot', // hot | top | new
    String query = '',
    int limit = 50,
    String timeFilter = 'week', // usado com top
  }) async {
    final clean = subreddit.trim().replaceAll(RegExp(r'^r/'), '');
    late Uri uri;
    if (query.trim().isNotEmpty) {
      uri = Uri.parse('https://www.reddit.com/r/$clean/search.json')
          .replace(queryParameters: {
        'q': query.trim(),
        'restrict_sr': '1',
        'sort': sort == 'new' ? 'new' : 'relevance',
        'limit': limit.toString(),
      });
    } else {
      uri = Uri.parse('https://www.reddit.com/r/$clean/$sort.json')
          .replace(queryParameters: {
        'limit': limit.toString(),
        if (sort == 'top') 't': timeFilter,
      });
    }
    final resp = await _client.get(
      uri,
      headers: {'User-Agent': userAgent, 'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode == 404) {
      throw Exception('Subreddit r/$clean não encontrado (404).');
    }
    if (resp.statusCode == 429) {
      throw Exception('Reddit limitou as requisições (429). Tente em instantes.');
    }
    if (resp.statusCode != 200) {
      throw Exception('Reddit HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final children =
        (data['data'] as Map<String, dynamic>?)?['children'] as List? ?? [];
    final result = <Wallpaper>[];
    for (final raw in children) {
      final post = (raw as Map<String, dynamic>)['data'] as Map? ?? {};
      final url = (post['url'] as String? ?? '').replaceAll('&amp;', '&');
      if (url.isEmpty || !isImageUrl(url)) continue;
      if (post['is_video'] == true) continue;

      // Maior variante do preview (preview.images[0].resolutions.last
      // ou .source) — é a maior versão que o Reddit entrega.
      String thumb = url;
      String medium = url;
      String full = url;
      int? width;
      int? height;
      final preview = post['preview'] as Map<String, dynamic>?;
      final images = preview?['images'] as List?;
      if (images != null && images.isNotEmpty) {
        final img = images.first as Map<String, dynamic>;
        final source = img['source'] as Map<String, dynamic>?;
        final resolutions = img['resolutions'] as List?;
        if (resolutions != null && resolutions.isNotEmpty) {
          final largest =
              resolutions.last as Map<String, dynamic>;
          medium = (largest['url'] as String? ?? url).replaceAll('&amp;', '&');
          width = largest['width'] as int?;
          height = largest['height'] as int?;
        }
        if (source != null) {
          final srcUrl =
              (source['url'] as String? ?? '').replaceAll('&amp;', '&');
          if (srcUrl.isNotEmpty) {
            full = srcUrl;
            width = source['width'] as int? ?? width;
            height = source['height'] as int? ?? height;
          }
        }
        // Miniatura: primeira resolução pequena, se houver.
        if (resolutions != null && resolutions.isNotEmpty) {
          thumb = ((resolutions.first as Map)['url'] as String? ?? url)
              .replaceAll('&amp;', '&');
        }
      }
      result.add(Wallpaper(
        id: 'reddit:${post['id'] ?? url.hashCode}',
        title: (post['title'] as String? ?? 'Post do Reddit').trim(),
        author: 'u/${post['author'] ?? 'desconhecido'}',
        source: 'reddit',
        sourceLabel: 'r/${post['subreddit'] ?? clean}',
        thumbUrl: thumb,
        mediumUrl: medium,
        fullUrl: full,
        width: width,
        height: height,
        pageUrl: 'https://www.reddit.com${post['permalink'] ?? ''}',
        subreddit: (post['subreddit'] as String?) ?? clean,
      ));
    }
    return result;
  }

  void dispose() => _client.close();
}
