import 'package:flutter/material.dart';
import 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
import '../models/wallpaper.dart';
import '../services/bing_service.dart';
import '../services/daily_service.dart';
import '../services/favorites_service.dart';
import '../services/nasa_service.dart';
import '../services/openverse_service.dart';
import '../services/pexels_service.dart';
import '../services/unsplash_service.dart';
import '../services/wallhaven_service.dart';
import '../services/reddit_service.dart';
import '../styles.dart';
import '../theme.dart';
import '../widgets/wallpaper_card.dart';
import 'detail_screen.dart';

/// Explorar: logo + SearchBar, seletor de fonte (dropdown),
/// chips de estilo e grade staggered (2 colunas em retrato).
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  final _searchController = TextEditingController();
  final _wallhaven = WallhavenService();
  final _openverse = OpenverseService();
  final _reddit = RedditService();
  final _bing = BingService();
  final _nasa = NasaService();

  WallpaperSource _source = WallpaperSource.wallhaven;
  StyleCategory _style = VistaraMuralisStyles.all.first;
  List<Wallpaper> _items = [];
  bool _loading = false;
  String? _error;
  int _page = 1;
  bool _hasMore = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _searchController.dispose();
    _wallhaven.dispose();
    _openverse.dispose();
    _reddit.dispose();
    _bing.dispose();
    _nasa.dispose();
    super.dispose();
  }

  Future<void> _load({bool reset = true}) async {
    if (_loading) return;
    if (reset) {
      _page = 1;
      _hasMore = true;
    }
    setState(() {
      _loading = true;
      _error = null;
      if (reset) _items = [];
    });
    try {
      final query = VistaraMuralisStyles.queryFor(
        searchText: _searchController.text,
        style: _style,
        source: _source.id,
      );
      List<Wallpaper> fetched;
      switch (_source) {
        case WallpaperSource.wallhaven:
          fetched = await _wallhaven.search(query: query, page: _page);
        case WallpaperSource.openverse:
          fetched = await _openverse.search(query: query, page: _page);
        case WallpaperSource.reddit:
          // Explorar via Reddit usa o subreddit padrão wallpapers.
          fetched = await _reddit.fetchSubreddit(
            subreddit: 'wallpapers',
            query: query,
          );
        case WallpaperSource.unsplash:
          final key = await SettingsStore.getUnsplashKey();
          if (key == null || key.isEmpty) {
            throw StateError(
              'Unsplash desabilitado: informe sua Access Key em Configurações.',
            );
          }
          fetched = await UnsplashService(apiKey: key)
              .search(query: query, page: _page);
        case WallpaperSource.pexels:
          final key = await SettingsStore.getPexelsKey();
          if (key == null || key.isEmpty) {
            throw StateError(
              'Pexels desabilitado: informe sua API key em Configurações.',
            );
          }
          fetched =
              await PexelsService(apiKey: key).search(query: query, page: _page);
        case WallpaperSource.bing:
          // Bing do dia não aceita busca: lista as imagens recentes
          // e filtra pelo texto, se digitado.
          fetched = await _bing.fetch();
          fetched = _filterByText(fetched, _searchController.text);
        case WallpaperSource.nasa:
          // NASA APOD: fotos recentes (DEMO_KEY por padrão; a chave
          // própria é recomendada — ver Configurações).
          final apiKey = await DailyStore.getNasaApiKey();
          fetched = await _nasa.fetchRecent(apiKey: apiKey);
          fetched = _filterByText(fetched, _searchController.text);
      }
      if (!mounted) return;
      setState(() {
        _items = reset ? fetched : [..._items, ...fetched];
        _hasMore = fetched.isNotEmpty;
        _page++;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString().replaceFirst('Exception: ', ''));
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  void _clearFilters() {
    _searchController.clear();
    setState(() => _style = VistaraMuralisStyles.all.first);
    _load();
  }

  /// Bing/NASA não têm busca por estilo: filtra a lista pelo texto.
  List<Wallpaper> _filterByText(List<Wallpaper> items, String text) {
    final q = text.trim().toLowerCase();
    if (q.isEmpty) return items;
    return items
        .where((w) =>
            w.title.toLowerCase().contains(q) ||
            w.author.toLowerCase().contains(q))
        .toList();
  }

  /// Bing e NASA são "foto do dia": os chips de estilo não se aplicam.
  bool get _isDailySource =>
      _source == WallpaperSource.bing || _source == WallpaperSource.nasa;

  String get _dailySourceInfo => _source == WallpaperSource.bing
      ? 'Bing do dia — uma foto nova por dia, sem chave. Toque numa imagem para ver em alta e aplicar.'
      : 'NASA APOD — a foto astronômica do dia. Vídeos não entram na lista. Toque numa imagem para ver em alta e aplicar.';

  @override
  Widget build(BuildContext context) {
    final isPortrait =
        MediaQuery.of(context).orientation == Orientation.portrait;
    return Scaffold(
      appBar: AppBar(
        title: Row(
          children: [
            Container(
              width: 36,
              height: 36,
              decoration: BoxDecoration(
                gradient: const LinearGradient(
                  colors: [VistaraMuralisTheme.accent, VistaraMuralisTheme.accentDeep],
                  begin: Alignment.topLeft,
                  end: Alignment.bottomRight,
                ),
                borderRadius: BorderRadius.circular(10),
              ),
              child: const Icon(Icons.wallpaper,
                  size: 20, color: Colors.white),
            ),
            const SizedBox(width: 12),
            const Text('Vistara Muralis'),
          ],
        ),
        actions: [
          IconButton(
            icon: const Icon(Icons.refresh),
            tooltip: 'Atualizar',
            onPressed: () => _load(),
          ),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Busca grande.
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 12),
            child: SearchBar(
              controller: _searchController,
              hintText: 'Buscar wallpapers...',
              leading: const Icon(Icons.search),
              trailing: [
                if (_searchController.text.isNotEmpty)
                  IconButton(
                    icon: const Icon(Icons.clear),
                    tooltip: 'Limpar busca',
                    onPressed: () {
                      _searchController.clear();
                      _load();
                    },
                  ),
              ],
              onChanged: (_) => setState(() {}),
              onSubmitted: (_) => _load(),
            ),
          ),
          // Seletor de fonte (dropdown).
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
            child: DropdownButtonFormField<WallpaperSource>(
              value: _source,
              isExpanded: true,
              decoration: const InputDecoration(
                labelText: 'Fonte',
                prefixIcon: Icon(Icons.public),
              ),
              items: WallpaperSource.values
                  .map((s) =>
                      DropdownMenuItem(value: s, child: Text(s.label)))
                  .toList(),
              onChanged: (v) {
                if (v == null) return;
                setState(() => _source = v);
                _load();
              },
            ),
          ),
          if (_isDailySource)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
              child: Container(
                width: double.infinity,
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: VistaraMuralisTheme.surface,
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(color: VistaraMuralisTheme.cardBorder),
                ),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const Icon(Icons.info_outline,
                        size: 20, color: VistaraMuralisTheme.accentSoft),
                    const SizedBox(width: 10),
                    Expanded(
                      child: Text(
                        _dailySourceInfo,
                        style: const TextStyle(
                          color: VistaraMuralisTheme.textSecondary,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            )
          else ...[
            const Padding(
              padding: EdgeInsets.fromLTRB(16, 0, 16, 8),
              child: Text(
                'Estilos',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w700,
                  color: VistaraMuralisTheme.textSecondary,
                ),
              ),
            ),
            // Chips de estilo.
            SizedBox(
              height: 40,
              child: ListView.separated(
                scrollDirection: Axis.horizontal,
                padding: const EdgeInsets.symmetric(horizontal: 16),
                itemCount: VistaraMuralisStyles.all.length,
                separatorBuilder: (_, __) => const SizedBox(width: 8),
                itemBuilder: (context, i) {
                  final style = VistaraMuralisStyles.all[i];
                  final selected = style.id == _style.id;
                  return ChoiceChip(
                    label: Text(style.label),
                    selected: selected,
                    onSelected: (_) {
                      setState(() => _style = style);
                      _load();
                    },
                  );
                },
              ),
            ),
            const SizedBox(height: 12),
          ],
          Expanded(child: _buildBody(isPortrait)),
        ],
      ),
    );
  }

  Widget _buildBody(bool isPortrait) {
    if (_loading && _items.isEmpty) {
      return const Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CircularProgressIndicator(),
            SizedBox(height: 16),
            Text(
              'Buscando wallpapers…',
              style: TextStyle(color: VistaraMuralisTheme.textSecondary),
            ),
          ],
        ),
      );
    }
    if (_error != null && _items.isEmpty) {
      return _StateMessage(
        icon: Icons.cloud_off,
        title: 'Não foi possível carregar',
        message: _error!,
        buttonLabel: 'Tentar novamente',
        onButtonPressed: () => _load(),
      );
    }
    if (_items.isEmpty) {
      return _StateMessage(
        icon: Icons.search_off,
        title: 'Nenhum wallpaper encontrado',
        message:
            'Tente outra busca, outro estilo ou outra fonte — ou limpe os filtros.',
        buttonLabel: 'Limpar busca',
        onButtonPressed: _clearFilters,
      );
    }
    return RefreshIndicator(
      onRefresh: () => _load(),
      child: MasonryGridView.count(
        crossAxisCount: isPortrait ? 2 : 4,
        mainAxisSpacing: 12,
        crossAxisSpacing: 12,
        padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
        itemCount: _items.length + (_hasMore ? 1 : 0),
        itemBuilder: (context, index) {
          if (index >= _items.length) {
            return Padding(
              padding: const EdgeInsets.symmetric(vertical: 16),
              child: Center(
                child: _loading
                    ? const CircularProgressIndicator()
                    : FilledButton.tonalIcon(
                        onPressed: () => _load(reset: false),
                        icon: const Icon(Icons.add),
                        label: const Text('Carregar mais'),
                      ),
              ),
            );
          }
          final item = _items[index];
          return WallpaperCard(
            item: item,
            onTap: () => Navigator.of(context).push(
              MaterialPageRoute(
                builder: (_) => DetailScreen(wallpaper: item),
              ),
            ),
          );
        },
      ),
    );
  }
}

/// Estado vazio / de erro: ícone num círculo, título, explicação
/// e um botão de ação bem visível.
class _StateMessage extends StatelessWidget {
  final IconData icon;
  final String title;
  final String message;
  final String buttonLabel;
  final VoidCallback onButtonPressed;

  const _StateMessage({
    required this.icon,
    required this.title,
    required this.message,
    required this.buttonLabel,
    required this.onButtonPressed,
  });

  @override
  Widget build(BuildContext context) {
    return Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 72,
              height: 72,
              decoration: const BoxDecoration(
                color: VistaraMuralisTheme.surface,
                shape: BoxShape.circle,
              ),
              child: Icon(icon, size: 36, color: VistaraMuralisTheme.textSecondary),
            ),
            const SizedBox(height: 16),
            Text(
              title,
              textAlign: TextAlign.center,
              style: const TextStyle(
                fontSize: 17,
                fontWeight: FontWeight.bold,
              ),
            ),
            const SizedBox(height: 8),
            Text(
              message,
              textAlign: TextAlign.center,
              style: const TextStyle(color: VistaraMuralisTheme.textSecondary),
            ),
            const SizedBox(height: 20),
            FilledButton.icon(
              onPressed: onButtonPressed,
              icon: const Icon(Icons.refresh),
              label: Text(buttonLabel),
            ),
          ],
        ),
      ),
    );
  }
}
