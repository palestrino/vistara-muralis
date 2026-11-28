import 'package:flutter/material.dart';
import 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
import '../models/wallpaper.dart';
import '../services/favorites_service.dart';
import '../theme.dart';
import '../widgets/wallpaper_card.dart';
import 'detail_screen.dart';

/// Favoritos salvos localmente (SharedPreferences JSON),
/// na mesma grade da tela Explorar.
class FavoritesScreen extends StatefulWidget {
  final VoidCallback? onExplore;
  const FavoritesScreen({super.key, this.onExplore});

  @override
  State<FavoritesScreen> createState() => _FavoritesScreenState();
}

class _FavoritesScreenState extends State<FavoritesScreen> {
  final _service = FavoritesService();
  List<Wallpaper> _items = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final items = await _service.load();
    if (!mounted) return;
    setState(() {
      _items = items;
      _loading = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    final isPortrait =
        MediaQuery.of(context).orientation == Orientation.portrait;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Favoritos'),
      ),
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : _items.isEmpty
              ? Center(
                  child: Padding(
                    padding: const EdgeInsets.all(24),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Container(
                          width: 88,
                          height: 88,
                          decoration: BoxDecoration(
                            color: VistaraMuralisTheme.accent.withOpacity(0.15),
                            shape: BoxShape.circle,
                          ),
                          child: const Icon(
                            Icons.favorite,
                            size: 44,
                            color: VistaraMuralisTheme.accentSoft,
                          ),
                        ),
                        const SizedBox(height: 20),
                        const Text(
                          'Nenhum favorito ainda',
                          style: TextStyle(
                            fontSize: 18,
                            fontWeight: FontWeight.bold,
                          ),
                        ),
                        const SizedBox(height: 8),
                        const Text(
                          'Toque no ♥ de um wallpaper para guardá-lo aqui.',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            color: VistaraMuralisTheme.textSecondary,
                          ),
                        ),
                        if (widget.onExplore != null) ...[
                          const SizedBox(height: 20),
                          FilledButton.icon(
                            onPressed: widget.onExplore,
                            icon: const Icon(Icons.explore),
                            label: const Text('Explorar wallpapers'),
                          ),
                        ],
                      ],
                    ),
                  ),
                )
              : Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Padding(
                      padding: const EdgeInsets.fromLTRB(16, 8, 16, 4),
                      child: Text(
                        '${_items.length} ${_items.length == 1 ? 'favorito' : 'favoritos'}',
                        style: const TextStyle(
                          fontSize: 13,
                          fontWeight: FontWeight.w700,
                          color: VistaraMuralisTheme.textSecondary,
                        ),
                      ),
                    ),
                    Expanded(
                      child: RefreshIndicator(
                        onRefresh: _load,
                        child: MasonryGridView.count(
                          crossAxisCount: isPortrait ? 2 : 4,
                          mainAxisSpacing: 12,
                          crossAxisSpacing: 12,
                          padding: const EdgeInsets.fromLTRB(16, 8, 16, 16),
                          itemCount: _items.length,
                          itemBuilder: (context, index) {
                            final item = _items[index];
                            return WallpaperCard(
                              item: item,
                              onTap: () async {
                                await Navigator.of(context).push(
                                  MaterialPageRoute(
                                    builder: (_) =>
                                        DetailScreen(wallpaper: item),
                                  ),
                                );
                                await _load();
                              },
                              // Desfavoritar no card remove da lista na hora.
                              onFavoriteChanged: (_) => _load(),
                            );
                          },
                        ),
                      ),
                    ),
                  ],
                ),
    );
  }
}
