/// Um wallpaper de qualquer fonte, normalizado para a UI.
/// [fullUrl] é a maior variante disponível (original);
/// [mediumUrl] é uma variante intermediária (quando a fonte oferece);
/// [thumbUrl] é a miniatura para a grade.
class Wallpaper {
  final String id;
  final String title;
  final String author;
  final String source; // wallhaven | reddit | openverse | unsplash | pexels | bing | nasa
  final String sourceLabel; // ex.: "Wallhaven", "r/wallpapers"
  final String thumbUrl;
  final String mediumUrl;
  final String fullUrl;
  final int? width;
  final int? height;
  final String? pageUrl; // página da fonte / post original
  final String? subreddit;
  final List<String> tags;

  const Wallpaper({
    required this.id,
    required this.title,
    required this.author,
    required this.source,
    required this.sourceLabel,
    required this.thumbUrl,
    required this.mediumUrl,
    required this.fullUrl,
    this.width,
    this.height,
    this.pageUrl,
    this.subreddit,
    this.tags = const [],
  });

  /// "1920x1080" ou null quando a fonte não informa a resolução.
  String? get resolutionLabel =>
      (width != null && height != null) ? '${width}x$height' : null;

  /// Razão de aspecto para a grade staggered (fallback 9/16).
  double get aspectRatio {
    if (width != null && height != null && height! > 0) {
      return width! / height!;
    }
    return 9 / 16;
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'title': title,
        'author': author,
        'source': source,
        'sourceLabel': sourceLabel,
        'thumbUrl': thumbUrl,
        'mediumUrl': mediumUrl,
        'fullUrl': fullUrl,
        'width': width,
        'height': height,
        'pageUrl': pageUrl,
        'subreddit': subreddit,
        'tags': tags,
      };

  factory Wallpaper.fromJson(Map<String, dynamic> json) => Wallpaper(
        id: json['id'] as String? ?? '',
        title: json['title'] as String? ?? '',
        author: json['author'] as String? ?? '',
        source: json['source'] as String? ?? '',
        sourceLabel: json['sourceLabel'] as String? ?? '',
        thumbUrl: json['thumbUrl'] as String? ?? '',
        mediumUrl: json['mediumUrl'] as String? ??
            (json['thumbUrl'] as String? ?? ''),
        fullUrl: json['fullUrl'] as String? ?? '',
        width: json['width'] as int?,
        height: json['height'] as int?,
        pageUrl: json['pageUrl'] as String?,
        subreddit: json['subreddit'] as String?,
        tags: (json['tags'] as List<dynamic>?)
                ?.map((e) => e.toString())
                .toList() ??
            const [],
      );
}

/// Fontes disponíveis no seletor da tela Explorar.
enum WallpaperSource {
  wallhaven('wallhaven', 'Wallhaven'),
  reddit('reddit', 'Reddit'),
  openverse('openverse', 'Openverse'),
  unsplash('unsplash', 'Unsplash (chave)'),
  pexels('pexels', 'Pexels (chave)'),
  bing('bing', 'Bing do dia'),
  nasa('nasa', 'NASA APOD');

  final String id;
  final String label;
  const WallpaperSource(this.id, this.label);
}
