import 'dart:math';
import 'package:flutter/material.dart';
import 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
import '../models/wallpaper.dart';
import '../services/bing_service.dart';
import '../services/daily_service.dart';
import '../services/nasa_service.dart';
import '../services/wallhaven_service.dart';
import '../styles.dart';
import '../theme.dart';
import '../widgets/wallpaper_card.dart';
import 'detail_screen.dart';

/// Tela inicial: título grande + busca + avatar, seletor de fonte
/// em chips, chips de categoria e grade de 2 colunas com coração
/// sobreposto. Botão flutuante "Surpreenda-me" abre um wallpaper
/// aleatório da lista atual (1 toque). Fontes: só Wallhaven,
/// Bing do dia e NASA APOD.
class HomeScreen extends StatefulWidget {
  final VoidCallback? onOpenProfile;
  const HomeScreen({super.key, this.onOpenProfile});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  final _searchController = TextEditingController();
  final _searchFocus = FocusNode();
  final _wallhaven = WallhavenService();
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
    _searchFocus.dispose();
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
      final query = VistaraMuralisStyles.queryFor(
        searchText: _searchController.text,
        style: _style,
        source: _source.id,
      );
      List<Wallpaper> fetched;
      switch (_source) {
        case WallpaperSource.wallhaven:
          fetched = await _wallhaven.search(query: query, page: _page);
        case WallpaperSource.bing:
          // Bing do dia não aceita busca: lista as imagens recentes
          // e filtra pelo texto, se digitado.
          fetched = await _bing.fetch();
          fetched = _filterByText(fetched, _searchController.text);
        case WallpaperSource.nasa:
          // NASA APOD: fotos recentes (DEMO_KEY por padrão; a chave
          // própria é recomendada — ver Perfil).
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

  /// Abre um wallpaper aleatório da lista atual (1 toque).
  Future<void> _surprise() async {
    if (_items.isEmpty) {
      await _load();
      if (_items.isEmpty || !mounted) return;
    }
    final item = _items[Random().nextInt(_items.length)];
    if (!mounted) return;
    Navigator.of(context).push(
      MaterialPageRoute(builder: (_) => DetailScreen(wallpaper: item)),
    );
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
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _surprise,
        backgroundColor: VistaraMuralisTheme.accent,
        foregroundColor: Colors.white,
        icon: const Icon(Icons.shuffle),
        label: const Text(
          'Surpreenda-me',
          style: TextStyle(fontWeight: FontWeight.w700),
        ),
      ),
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Título grande + busca + avatar.
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 4),
              child: Row(
                children: [
                  const Expanded(
                    child: Text(
                      'Vistara Muralis',
                      style: TextStyle(
                        fontSize: 28,
                        fontWeight: FontWeight.bold,
                        color: VistaraMuralisTheme.textPrimary,
                      ),
                    ),
                  ),
                  IconButton(
                    icon: const Icon(Icons.search),
                    tooltip: 'Buscar',
                    onPressed: () => _searchFocus.requestFocus(),
                  ),
                  if (widget.onOpenProfile != null)
                    GestureDetector(
                      onTap: widget.onOpenProfile,
                      child: Container(
                        width: 40,
                        height: 40,
                        decoration: BoxDecoration(
                          color: VistaraMuralisTheme.surface,
                          shape: BoxShape.circle,
                          border: Border.all(
                            color: VistaraMuralisTheme.cardBorder,
                          ),
                        ),
                        child: const Icon(
                          Icons.person,
                          color: VistaraMuralisTheme.textSecondary,
                        ),
                      ),
                    ),
                ],
              ),
            ),
            // Busca.
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 12),
              child: SearchBar(
                controller: _searchController,
                focusNode: _searchFocus,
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
            // Seletor de fonte em chips.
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
              // Chips de categoria.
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
        padding: const EdgeInsets.fromLTRB(16, 4, 16, 96),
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
