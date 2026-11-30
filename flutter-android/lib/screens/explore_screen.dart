import 'package:flutter/material.dart';
import 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
import '../models/wallpaper.dart';
import '../services/bing_service.dart';
import '../services/daily_service.dart';
import '../services/nasa_service.dart';
import '../services/wallhaven_service.dart';
import '../theme.dart';
import '../widgets/wallpaper_card.dart';
import 'detail_screen.dart';

/// Explorar: busca por texto + seletor de fonte em chips e grade
/// de resultados. Toque longo num card favorita/desfavorita.
/// Usado também pelas coleções prontas da Biblioteca, que abrem
/// a tela já com a busca da coleção ([initialQuery]).
class ExploreScreen extends StatefulWidget {
  final String? initialQuery;
  const ExploreScreen({super.key, this.initialQuery});

  @override
  State<ExploreScreen> createState() => _ExploreScreenState();
}

class _ExploreScreenState extends State<ExploreScreen> {
  final _searchController = TextEditingController();
  final _wallhaven = WallhavenService();
  final _bing = BingService();
  final _nasa = NasaService();

  WallpaperSource _source = WallpaperSource.wallhaven;
  List<Wallpaper> _items = [];
  bool _loading = false;
  String? _error;
  int _page = 1;
  bool _hasMore = true;

  @override
  void initState() {
    super.initState();
    if (widget.initialQuery != null && widget.initialQuery!.isNotEmpty) {
      _searchController.text = widget.initialQuery!;
    }
    _load();
  }

  @override
  void dispose() {
    _searchController.dispose();
    _wallhaven.dispose();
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
      final query = _searchController.text.trim();
      List<Wallpaper> fetched;
      switch (_source) {
        case WallpaperSource.wallhaven:
          fetched = await _wallhaven.search(query: query, page: _page);
        case WallpaperSource.bing:
          fetched = await _bing.fetch();
          fetched = _filterByText(fetched, query);
        case WallpaperSource.nasa:
          final apiKey = await DailyStore.getNasaApiKey();
          fetched = await _nasa.fetchRecent(apiKey: apiKey);
          fetched = _filterByText(fetched, query);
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

  List<Wallpaper> _filterByText(List<Wallpaper> items, String text) {
    final q = text.trim().toLowerCase();
    if (q.isEmpty) return items;
    return items
        .where((w) =>
            w.title.toLowerCase().contains(q) ||
            w.author.toLowerCase().contains(q))
        .toList();
  }

  void _snack(String message) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(message),
        action: SnackBarAction(
          label: 'OK',
          onPressed: () =>
              ScaffoldMessenger.of(context).hideCurrentSnackBar(),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final isPortrait =
        MediaQuery.of(context).orientation == Orientation.portrait;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Explorar'),
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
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
          SizedBox(
            height: 40,
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 16),
              itemCount: WallpaperSource.values.length,
              separatorBuilder: (_, __) => const SizedBox(width: 8),
              itemBuilder: (context, i) {
                final source = WallpaperSource.values[i];
                final selected = source == _source;
                return ChoiceChip(
                  label: Text(source.label),
                  selected: selected,
                  onSelected: (_) {
                    if (selected) return;
                    setState(() => _source = source);
                    _load();
                  },
                );
              },
            ),
          ),
          const SizedBox(height: 12),
          Expanded(child: _buildBody(isPortrait)),
        ],
      ),
    );
  }

  Widget _buildBody(bool isPortrait) {
    if (_loading && _items.isEmpty) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_error != null && _items.isEmpty) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(Icons.cloud_off, size: 48,
                  color: VistaraMuralisTheme.textSecondary),
              const SizedBox(height: 16),
              const Text(
                'Não foi possível carregar',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: 8),
              Text(
                _error!,
                textAlign: TextAlign.center,
                style: const TextStyle(
                  color: VistaraMuralisTheme.textSecondary,
                ),
              ),
              const SizedBox(height: 20),
              FilledButton.icon(
                onPressed: () => _load(),
                icon: const Icon(Icons.refresh),
                label: const Text('Tentar novamente'),
              ),
            ],
          ),
        ),
      );
    }
    if (_items.isEmpty) {
      return const Center(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.search_off, size: 48,
                  color: VistaraMuralisTheme.textSecondary),
              SizedBox(height: 16),
              Text(
                'Nenhum wallpaper encontrado',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              SizedBox(height: 8),
              Text(
                'Tente outra busca ou outra fonte.',
                textAlign: TextAlign.center,
                style: TextStyle(color: VistaraMuralisTheme.textSecondary),
              ),
            ],
          ),
        ),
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
            onFavoriteChanged: (fav) => _snack(
              fav
                  ? 'Adicionado aos favoritos ♥'
                  : 'Removido dos favoritos.',
            ),
          );
        },
      ),
    );
  }
}
