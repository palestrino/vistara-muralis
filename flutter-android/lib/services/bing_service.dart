import 'dart:convert';
import 'package:http/http.dart' as http;
import '../models/wallpaper.dart';

/// Bing — imagem do dia, API pública sem chave.
/// GET https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=pt-BR
/// Cada item tem `url` (ex.: /th?id=OHR.…_1920x1080.jpg), `urlbase`,
/// `title`, `copyright` e `startdate` (AAAAMMDD).
class BingService {
  static const String _base =
      'https://www.bing.com/HPImageArchive.aspx';
  final http.Client _client;

  BingService({http.Client? client}) : _client = client ?? http.Client();

  /// Últimas [count] imagens do dia (a mais recente primeiro).
  Future<List<Wallpaper>> fetch({int count = 8}) async {
    final uri = Uri.parse(_base).replace(queryParameters: {
      'format': 'js',
      'idx': '0',
      'n': count.toString(),
      'mkt': 'pt-BR',
    });
    final resp = await _client.get(
      uri,
      headers: {'Accept': 'application/json'},
    ).timeout(const Duration(seconds: 20));
    if (resp.statusCode != 200) {
      throw Exception('Bing HTTP ${resp.statusCode}');
    }
    final data = jsonDecode(resp.body) as Map<String, dynamic>;
    final images = (data['images'] as List<dynamic>? ?? []);
    return images
        .map((raw) => _toWallpaper(raw as Map<String, dynamic>))
        .where((w) => w.fullUrl.isNotEmpty)
        .toList();
  }

  /// A imagem de hoje. Prefere a variante UHD (`urlbase` + `_UHD.jpg`)
  /// quando ela existe (verificado com HEAD); senão usa a URL padrão
  /// 1920x1080, que sempre existe.
  Future<Wallpaper?> fetchToday() async {
    final items = await fetch(count: 1);
    if (items.isEmpty) return null;
    final today = items.first;
    final uhd = _uhdUrl(today);
    if (uhd == null) return today;
    if (await _exists(uhd)) {
      return Wallpaper(
        id: today.id,
        title: today.title,
        author: today.author,
        source: today.source,
        sourceLabel: today.sourceLabel,
        thumbUrl: today.thumbUrl,
        mediumUrl: today.mediumUrl,
        fullUrl: uhd,
        width: today.width,
        height: today.height,
        pageUrl: today.pageUrl,
        subreddit: today.subreddit,
        tags: today.tags,
      );
    }
    return today;
  }

  /// URL UHD derivada do fullUrl padrão: a variante UHD do Bing é
  /// `urlbase` + `_UHD.jpg`, ou seja, o mesmo `id` com `_1920x1080.jpg`
  /// trocado por `_UHD.jpg` (a URL tem parâmetros depois de `.jpg`,
  /// por isso o regex não usa `$`). Devolve null se não der para derivar.
  static String? _uhdUrl(Wallpaper w) {
    final url = w.fullUrl;
    final match = RegExp(r'_(\d+)x(\d+)\.jpg').firstMatch(url);
    if (match == null) return null;
    return url.replaceFirst(
      '_${match.group(1)}x${match.group(2)}.jpg',
      '_UHD.jpg',
    );
  }

  Future<bool> _exists(String url) async {
    try {
      final resp = await _client
          .head(Uri.parse(url))
          .timeout(const Duration(seconds: 8));
      return resp.statusCode == 200;
    } catch (_) {
      return false;
    }
  }

  Wallpaper _toWallpaper(Map<String, dynamic> item) {
    final url = (item['url'] as String? ?? '').trim();
    final urlbase = (item['urlbase'] as String? ?? '').trim();
    final startdate = (item['startdate'] as String? ?? '').trim();
    final title = (item['title'] as String? ?? '').trim();
    final copyright = (item['copyright'] as String? ?? '').trim();
    final copyrightLink = (item['copyrightlink'] as String? ?? '').trim();
    // fullUrl padrão = URL 1920x1080 garantida; o UHD é verificado
    // em fetchToday() (o fullUrl lá vira urlbase + _UHD.jpg).
    final full = url.isNotEmpty ? 'https://www.bing.com$url' : '';
    final size = _sizeFromUrl(url);
    return Wallpaper(
      id: 'bing:$startdate',
      title: title.isNotEmpty ? title : (copyright.isNotEmpty ? copyright : 'Bing do dia'),
      author: copyright.isNotEmpty ? copyright : 'Bing',
      source: 'bing',
      sourceLabel: 'Bing do dia',
      thumbUrl: full,
      mediumUrl: full,
      fullUrl: full,
      width: size.$1,
      height: size.$2,
      pageUrl: copyrightLink.isNotEmpty
          ? copyrightLink
          : (urlbase.isNotEmpty ? 'https://www.bing.com$urlbase' : null),
      tags: const ['bing'],
    );
  }

  /// Extrai (largura, altura) de URLs como “…_1920x1080.jpg”.
  static (int?, int?) _sizeFromUrl(String url) {
    final match = RegExp(r'_(\d+)x(\d+)\.').firstMatch(url);
    if (match == null) return (null, null);
    return (int.tryParse(match.group(1)!), int.tryParse(match.group(2)!));
  }

  void dispose() => _client.close();
}
