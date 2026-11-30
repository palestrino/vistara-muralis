/// Estilos de wallpaper e o mapeamento de cada estilo para a
/// query do Wallhaven. A busca por texto do usuário tem prioridade
/// sobre o estilo; o estilo é usado como query quando não há texto
/// digitado. Bing e NASA APOD são "foto do dia" e não aceitam
/// busca por estilo.
class StyleCategory {
  final String id;
  final String label;
  final String wallhavenQuery;

  const StyleCategory({
    required this.id,
    required this.label,
    required this.wallhavenQuery,
  });
}

class VistaraMuralisStyles {
  static const List<StyleCategory> all = [
    StyleCategory(
      id: 'todos',
      label: 'Para você',
      wallhavenQuery: '',
    ),
    StyleCategory(
      id: 'natureza',
      label: 'Natureza',
      wallhavenQuery: 'nature',
    ),
    StyleCategory(
      id: 'minimalista',
      label: 'Minimalista',
      wallhavenQuery: 'minimal',
    ),
    StyleCategory(
      id: 'espaco',
      label: 'Espaço',
      wallhavenQuery: 'space',
    ),
    StyleCategory(
      id: 'anime',
      label: 'Anime',
      wallhavenQuery: 'anime',
    ),
    StyleCategory(
      id: 'abstrato',
      label: 'Abstrato',
      wallhavenQuery: 'abstract',
    ),
    StyleCategory(
      id: 'quatrok',
      label: '4K',
      wallhavenQuery: '4k',
    ),
    StyleCategory(
      id: 'escuro',
      label: 'Escuro',
      wallhavenQuery: 'dark',
    ),
    StyleCategory(
      id: 'neon',
      label: 'Neon',
      wallhavenQuery: 'neon',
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
