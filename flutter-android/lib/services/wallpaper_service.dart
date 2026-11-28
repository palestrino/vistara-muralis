import 'dart:io';
import 'package:http/http.dart' as http;
import 'package:path_provider/path_provider.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:wallpaper_manager_flutter/wallpaper_manager_flutter.dart';
import '../models/wallpaper.dart';
import '../styles.dart';

/// Qualidade máxima permitida pelo dispositivo + baixar + aplicar.
///
/// Resolução do aparelho (em pixels físicos):
///   larguraPx = MediaQuery.size.width  * devicePixelRatio
///   alturaPx  = MediaQuery.size.height * devicePixelRatio
/// A maior variante que cubra essa resolução é escolhida; como as
/// fontes entregam o arquivo original, na prática o original é
/// usado em "Automática" e "Original" — a diferença está no
/// "Economizar dados", que usa a variante média.
class WallpaperService {
  final http.Client _client;
  WallpaperService({http.Client? client}) : _client = client ?? http.Client();

  /// URL a baixar/aplicar para este wallpaper, conforme a qualidade
  /// configurada e a resolução do aparelho.
  String bestUrl(
    Wallpaper wallpaper, {
    required double devicePixelWidth,
    required double devicePixelHeight,
    DownloadQuality quality = DownloadQuality.auto,
  }) {
    switch (quality) {
      case DownloadQuality.dataSaver:
        return wallpaper.mediumUrl.isNotEmpty
            ? wallpaper.mediumUrl
            : wallpaper.fullUrl;
      case DownloadQuality.original:
        return wallpaper.fullUrl;
      case DownloadQuality.auto:
        // Se a fonte informa a resolução e ela já cobre a tela,
        // o original é a melhor escolha. Se não cobre (ou não
        // informa), o original continua sendo a maior variante
        // disponível — nunca fazemos upscale de uma miniatura.
        if (wallpaper.source == 'unsplash' &&
            wallpaper.fullUrl.contains('images.unsplash.com')) {
          // Unsplash `raw` aceita w/h: pede exatamente a tela,
          // sem ultrapassar o original.
          final w = devicePixelWidth.round();
          final h = devicePixelHeight.round();
          final sep = wallpaper.fullUrl.contains('?') ? '&' : '?';
          return '${wallpaper.fullUrl}${sep}w=$w&h=$h&fit=crop&q=90';
        }
        return wallpaper.fullUrl;
    }
  }

  /// Baixa a imagem (na melhor URL) para um arquivo temporário
  /// e devolve o [File]. Usado tanto por Baixar quanto por Aplicar.
  Future<File> downloadToTempFile(
    Wallpaper wallpaper, {
    required double devicePixelWidth,
    required double devicePixelHeight,
    DownloadQuality quality = DownloadQuality.auto,
  }) async {
    final url = bestUrl(
      wallpaper,
      devicePixelWidth: devicePixelWidth,
      devicePixelHeight: devicePixelHeight,
      quality: quality,
    );
    final resp = await _client
        .get(Uri.parse(url), headers: {'User-Agent': 'VistaraMuralis/1.0'})
        .timeout(const Duration(seconds: 60));
    if (resp.statusCode != 200) {
      throw Exception('Falha ao baixar a imagem (HTTP ${resp.statusCode}).');
    }
    final dir = await getTemporaryDirectory();
    final ext = _extensionFromUrl(url);
    final file = File(
      '${dir.path}/vistara-muralis_${wallpaper.id.replaceAll(RegExp(r'[^a-zA-Z0-9_-]'), '_')}.$ext',
    );
    await file.writeAsBytes(resp.bodyBytes);
    return file;
  }

  /// Salva o wallpaper na galeria/Downloads (pasta Vistara Muralis).
  /// Retorna o caminho do arquivo salvo.
  Future<String> saveToGallery(
    Wallpaper wallpaper, {
    required double devicePixelWidth,
    required double devicePixelHeight,
    DownloadQuality quality = DownloadQuality.auto,
  }) async {
    await _ensureStoragePermission();
    final file = await downloadToTempFile(
      wallpaper,
      devicePixelWidth: devicePixelWidth,
      devicePixelHeight: devicePixelHeight,
      quality: quality,
    );
    final downloads = await _downloadsDirectory();
    final vistara-muralisDir = Directory('${downloads.path}/Vistara Muralis');
    if (!await vistara-muralisDir.exists()) {
      await vistara-muralisDir.create(recursive: true);
    }
    final ext = _extensionFromUrl(file.path);
    final target = File(
      '${vistara-muralisDir.path}/vistara-muralis_${wallpaper.id.replaceAll(RegExp(r'[^a-zA-Z0-9_-]'), '_')}.$ext',
    );
    await file.copy(target.path);
    return target.path;
  }

  /// Aplica o wallpaper. [location]: 1 = tela inicial,
  /// 2 = tela de bloqueio, 3 = ambas (constantes do plugin).
  Future<bool> apply(
    Wallpaper wallpaper, {
    required double devicePixelWidth,
    required double devicePixelHeight,
    DownloadQuality quality = DownloadQuality.auto,
    required int location,
  }) async {
    final file = await downloadToTempFile(
      wallpaper,
      devicePixelWidth: devicePixelWidth,
      devicePixelHeight: devicePixelHeight,
      quality: quality,
    );
    return WallpaperManagerFlutter().setWallpaper(file, location);
  }

  Future<void> _ensureStoragePermission() async {
    // Android 13+: READ_MEDIA_IMAGES; anteriores: WRITE_EXTERNAL_STORAGE.
    // O plugin permission_handler resolve o status correto por versão.
    if (await Permission.storage.isGranted ||
        await Permission.photos.isGranted) {
      return;
    }
    final storage = await Permission.storage.request();
    if (storage.isGranted) return;
    final photos = await Permission.photos.request();
    if (!photos.isGranted && !storage.isGranted) {
      throw Exception(
        'Permissão de armazenamento negada. Libere em Configurações do sistema.',
      );
    }
  }

  Future<Directory> _downloadsDirectory() async {
    // getDownloadsDirectory existe no Android; fallback para o
    // diretório externo da app caso retorne null.
    final downloads = await getDownloadsDirectory();
    if (downloads != null) return downloads;
    final external = await getExternalStorageDirectory();
    if (external != null) return external;
    return getApplicationDocumentsDirectory();
  }

  static String _extensionFromUrl(String url) {
    final clean = url.toLowerCase().split('?').first;
    if (clean.endsWith('.png')) return 'png';
    if (clean.endsWith('.webp')) return 'webp';
    if (clean.endsWith('.gif')) return 'gif';
    return 'jpg';
  }

  void dispose() => _client.close();
}

/// Atalhos legíveis para as constantes do plugin
/// (wallpaper_manager_flutter 1.x: classe WallpaperManagerFlutter,
/// método de instância setWallpaper(File, location)).
class WallpaperLocation {
  static const int home = WallpaperManagerFlutter.homeScreen;
  static const int lock = WallpaperManagerFlutter.lockScreen;
  static const int both = WallpaperManagerFlutter.bothScreens;
}
