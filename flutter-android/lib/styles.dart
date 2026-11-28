/// Estilos de wallpaper e o mapeamento de cada estilo para
/// query/tags por fonte. A busca por texto do usuário tem
/// prioridade sobre o estilo; o estilo é usado como query
/// quando não há texto digitado.
class StyleCategory {
  final String id;
  final String label;
  final String wallhavenQuery;
  final String openverseQuery;
  final String unsplashQuery;
  final String pexelsQuery;
  final String redditQuery;

  const StyleCategory({
    required this.id,
    required this.label,
    required this.wallhavenQuery,
    required this.openverseQuery,
    required this.unsplashQuery,
    required this.pexelsQuery,
    required this.redditQuery,
  });
}

class VistaraMuralisStyles {
  static const List<StyleCategory> all = [
    StyleCategory(
      id: 'todos',
      label: 'Todos',
      wallhavenQuery: '',
      openverseQuery: 'wallpaper',
      unsplashQuery: 'wallpaper',
      pexelsQuery: 'wallpaper',
      redditQuery: '',
    ),
    StyleCategory(
      id: 'natureza',
      label: 'Natureza',
      wallhavenQuery: 'nature',
      openverseQuery: 'nature landscape',
      unsplashQuery: 'nature',
      pexelsQuery: 'nature',
      redditQuery: 'nature',
    ),
    StyleCategory(
      id: 'cidade',
      label: 'Cidade',
      wallhavenQuery: 'city',
      openverseQuery: 'city skyline',
      unsplashQuery: 'city',
      pexelsQuery: 'city',
      redditQuery: 'city',
    ),
    StyleCategory(
      id: 'abstrato',
      label: 'Abstrato',
      wallhavenQuery: 'abstract',
      openverseQuery: 'abstract art',
      unsplashQuery: 'abstract',
      pexelsQuery: 'abstract',
      redditQuery: 'abstract',
    ),
    StyleCategory(
      id: 'espaco',
      label: 'Espaço',
      wallhavenQuery: 'space',
      openverseQuery: 'space stars galaxy',
      unsplashQuery: 'space',
      pexelsQuery: 'space',
      redditQuery: 'space',
    ),
    StyleCategory(
      id: 'minimalista',
      label: 'Minimalista',
      wallhavenQuery: 'minimal',
      openverseQuery: 'minimalist',
      unsplashQuery: 'minimal',
      pexelsQuery: 'minimal',
      redditQuery: 'minimal',
    ),
    StyleCategory(
      id: 'anime',
      label: 'Anime',
      wallhavenQuery: 'anime',
      openverseQuery: 'anime',
      unsplashQuery: 'anime',
      pexelsQuery: 'anime',
      redditQuery: 'anime',
    ),
    StyleCategory(
      id: 'animais',
      label: 'Animais',
      wallhavenQuery: 'animal',
      openverseQuery: 'animals wildlife',
      unsplashQuery: 'animals',
      pexelsQuery: 'animals',
      redditQuery: 'animals',
    ),
    StyleCategory(
      id: 'carros',
      label: 'Carros',
      wallhavenQuery: 'car',
      openverseQuery: 'car automobile',
      unsplashQuery: 'car',
      pexelsQuery: 'car',
      redditQuery: 'car',
    ),
    StyleCategory(
      id: 'praia',
      label: 'Praia e Mar',
      wallhavenQuery: 'beach',
      openverseQuery: 'beach sea ocean',
      unsplashQuery: 'beach',
      pexelsQuery: 'beach',
      redditQuery: 'beach',
    ),
    StyleCategory(
      id: 'montanhas',
      label: 'Montanhas',
      wallhavenQuery: 'mountain',
      openverseQuery: 'mountains',
      unsplashQuery: 'mountains',
      pexelsQuery: 'mountains',
      redditQuery: 'mountains',
    ),
    StyleCategory(
      id: 'amoled',
      label: 'AMOLED',
      wallhavenQuery: 'dark',
      openverseQuery: 'dark black background',
      unsplashQuery: 'dark',
      pexelsQuery: 'dark black',
      redditQuery: 'amoled',
    ),
    StyleCategory(
      id: 'flores',
      label: 'Flores',
      wallhavenQuery: 'flower',
      openverseQuery: 'flowers',
      unsplashQuery: 'flowers',
      pexelsQuery: 'flowers',
      redditQuery: 'flowers',
    ),
    StyleCategory(
      id: 'arquitetura',
      label: 'Arquitetura',
      wallhavenQuery: 'architecture',
      openverseQuery: 'architecture building',
      unsplashQuery: 'architecture',
      pexelsQuery: 'architecture',
      redditQuery: 'architecture',
    ),
    StyleCategory(
      id: 'tecnologia',
      label: 'Tecnologia',
      wallhavenQuery: 'technology',
      openverseQuery: 'technology computer',
      unsplashQuery: 'technology',
      pexelsQuery: 'technology',
      redditQuery: 'technology',
    ),
  ];

  static StyleCategory byId(String id) =>
      all.firstWhere((s) => s.id == id, orElse: () => all.first);

  /// Query efetiva: texto do usuário vence; senão, a query do estilo
  /// para a fonte indicada.
  static String queryFor({
    required String searchText,
    required StyleCategory style,
    required String source,
  }) {
    final text = searchText.trim();
    if (text.isNotEmpty) return text;
    switch (source) {
      case 'wallhaven':
        return style.wallhavenQuery;
      case 'openverse':
        return style.openverseQuery;
      case 'unsplash':
        return style.unsplashQuery;
      case 'pexels':
        return style.pexelsQuery;
      case 'reddit':
        return style.redditQuery;
      case 'bing':
      case 'nasa':
        // Bing do dia e NASA APOD são "foto do dia": não aceitam
        // busca por estilo — a Home ignora a query nessas fontes.
        return '';
      default:
        return style.wallhavenQuery;
    }
  }
}

/// Qualidade de download/aplicação (Configurações).
enum DownloadQuality {
  auto,
  original,
  dataSaver;

  String get label => switch (this) {
        DownloadQuality.auto => 'Automática (recomendado)',
        DownloadQuality.original => 'Original',
        DownloadQuality.dataSaver => 'Economizar dados',
      };

  String get storageValue => name;

  static DownloadQuality fromStorage(String? value) =>
      DownloadQuality.values.firstWhere(
        (q) => q.name == value,
        orElse: () => DownloadQuality.auto,
      );
}
