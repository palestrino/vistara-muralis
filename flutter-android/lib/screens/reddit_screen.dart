import 'package:flutter/material.dart';
import 'package:flutter_staggered_grid_view/flutter_staggered_grid_view.dart';
import '../models/wallpaper.dart';
import '../services/favorites_service.dart';
import '../services/reddit_service.dart';
import '../theme.dart';
import '../widgets/wallpaper_card.dart';
import 'detail_screen.dart';

/// Aba Reddit: campo para adicionar subreddit, lista editável em
/// chips (tocar seleciona, ✕ remove), ordenação hot/top/new em
/// chips e grade de imagens (filtro só-imagens no RedditService).
class RedditScreen extends StatefulWidget {
  const RedditScreen({super.key});

  @override
  State<RedditScreen> createState() => _RedditScreenState();
}

class _RedditScreenState extends State<RedditScreen> {
  final _service = RedditService();
  final _addController = TextEditingController();
  List<String> _subs = List.of(RedditService.defaultSubreddits);
  String _subreddit = 'wallpapers';
  String _sort = 'hot';
  List<Wallpaper> _items = [];
  bool _loading = false;
  String? _error;

  static const List<(String, String)> _sorts = [
    ('hot', 'Hot'),
    ('top', 'Top'),
    ('new', 'New'),
  ];

  @override
  void initState() {
    super.initState();
    _init();
  }

  Future<void> _init() async {
    _subs = await SubredditStore.load();
    if (!_subs.contains(_subreddit)) _subreddit = _subs.first;
    if (mounted) setState(() {});
    await _load();
  }

  @override
  void dispose() {
    _addController.dispose();
    _service.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    if (_loading) return;
    setState(() {
      _loading = true;
      _error = null;
      _items = [];
    });
    try {
      final items = await _service.fetchSubreddit(
        subreddit: _subreddit,
        sort: _sort,
      );
      if (!mounted) return;
      setState(() => _items = items);
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e.toString().replaceFirst('Exception: ', ''));
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  Future<void> _addSubreddit() async {
    final name =
        _addController.text.trim().replaceAll(RegExp(r'^r/'), '');
    if (name.isEmpty || _subs.contains(name)) return;
    _subs = [..._subs, name];
    await SubredditStore.save(_subs);
    _addController.clear();
    setState(() => _subreddit = name);
    await _load();
  }

  Future<void> _removeSubreddit(String name) async {
    _subs = List.of(_subs)..remove(name);
    if (_subs.isEmpty) {
      _subs = List.of(RedditService.defaultSubreddits);
    }
    await SubredditStore.save(_subs);
    final changed = !_subs.contains(_subreddit);
    if (changed) _subreddit = _subs.first;
    setState(() {});
    if (changed) await _load();
  }

  void _selectSubreddit(String name) {
    if (name == _subreddit) return;
    setState(() => _subreddit = name);
    _load();
  }

  @override
  Widget build(BuildContext context) {
    final isPortrait =
        MediaQuery.of(context).orientation == Orientation.portrait;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Reddit'),
        actions: [
          IconButton(
            icon: const Icon(Icons.refresh),
            tooltip: 'Atualizar',
            onPressed: _load,
          ),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Adicionar subreddit.
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 12),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _addController,
                    textInputAction: TextInputAction.done,
                    onSubmitted: (_) => _addSubreddit(),
                    decoration: const InputDecoration(
                      hintText: 'Adicionar subreddit…',
                      prefixText: 'r/',
                      prefixIcon: Icon(Icons.forum),
                    ),
                  ),
                ),
                const SizedBox(width: 12),
                FilledButton.icon(
                  onPressed: _addSubreddit,
                  icon: const Icon(Icons.add),
                  label: const Text('Adicionar'),
                ),
              ],
            ),
          ),
          const Padding(
            padding: EdgeInsets.fromLTRB(16, 0, 16, 8),
            child: Text(
              'Meus subreddits — toque para abrir, ✕ para remover',
              style: TextStyle(
                fontSize: 13,
                fontWeight: FontWeight.w700,
                color: VistaraMuralisTheme.textSecondary,
              ),
            ),
          ),
          // Seletor de subreddit (chips editáveis).
          SizedBox(
            height: 40,
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 16),
              itemCount: _subs.length,
              separatorBuilder: (_, __) => const SizedBox(width: 8),
              itemBuilder: (context, i) {
                final sub = _subs[i];
                return InputChip(
                  label: Text('r/$sub'),
                  selected: sub == _subreddit,
                  onSelected: (_) => _selectSubreddit(sub),
                  onDeleted: () => _removeSubreddit(sub),
                );
              },
            ),
          ),
          const SizedBox(height: 12),
          // Ordenação em chips.
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Wrap(
              spacing: 8,
              children: _sorts
                  .map(
                    (s) => ChoiceChip(
                      label: Text(s.$2),
                      selected: _sort == s.$1,
                      onSelected: (_) {
                        setState(() => _sort = s.$1);
                        _load();
                      },
                    ),
                  )
                  .toList(),
            ),
          ),
          const Padding(
            padding: EdgeInsets.fromLTRB(16, 12, 16, 4),
            child: Text(
              'Somente posts com imagem (i.redd.it / preview / jpg, png, webp). Toque no post para ver em alta e aplicar.',
              style: TextStyle(
                fontSize: 12,
                color: VistaraMuralisTheme.textSecondary,
              ),
            ),
          ),
          const SizedBox(height: 8),
          Expanded(child: _buildBody(isPortrait)),
        ],
      ),
    );
  }

  Widget _buildBody(bool isPortrait) {
    if (_loading) {
      return const Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            CircularProgressIndicator(),
            SizedBox(height: 16),
            Text(
              'Carregando r/…',
              style: TextStyle(color: VistaraMuralisTheme.textSecondary),
            ),
          ],
        ),
      );
    }
    if (_error != null) {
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
                child: const Icon(
                  Icons.cloud_off,
                  size: 36,
                  color: VistaraMuralisTheme.textSecondary,
                ),
              ),
              const SizedBox(height: 16),
              const Text(
                'Não foi possível carregar',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: 8),
              Text(
                _error!,
                textAlign: TextAlign.center,
                style: const TextStyle(color: VistaraMuralisTheme.textSecondary),
              ),
              const SizedBox(height: 20),
              FilledButton.icon(
                onPressed: _load,
                icon: const Icon(Icons.refresh),
                label: const Text('Tentar novamente'),
              ),
            ],
          ),
        ),
      );
    }
    if (_items.isEmpty) {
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
                child: const Icon(
                  Icons.forum,
                  size: 36,
                  color: VistaraMuralisTheme.textSecondary,
                ),
              ),
              const SizedBox(height: 16),
              const Text(
                'Nenhuma imagem por aqui',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: 8),
              const Text(
                'Este subreddit / ordenação não trouxe imagens. Tente outra ordenação ou outro subreddit.',
                textAlign: TextAlign.center,
                style: TextStyle(color: VistaraMuralisTheme.textSecondary),
              ),
              const SizedBox(height: 20),
              FilledButton.icon(
                onPressed: _load,
                icon: const Icon(Icons.refresh),
                label: const Text('Tentar novamente'),
              ),
            ],
          ),
        ),
      );
    }
    return RefreshIndicator(
      onRefresh: _load,
      child: MasonryGridView.count(
        crossAxisCount: isPortrait ? 2 : 4,
        mainAxisSpacing: 12,
        crossAxisSpacing: 12,
        padding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
        itemCount: _items.length,
        itemBuilder: (context, index) {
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
