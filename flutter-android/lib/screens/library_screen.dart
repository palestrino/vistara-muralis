import 'dart:io';
import 'package:cached_network_image/cached_network_image.dart';
import 'package:flutter/material.dart';
import 'package:path_provider/path_provider.dart';
import 'package:wallpaper_manager_flutter/wallpaper_manager_flutter.dart';
import '../models/wallpaper.dart';
import '../services/favorites_service.dart';
import '../theme.dart';
import 'detail_screen.dart';
import 'explore_screen.dart';
import 'favorites_screen.dart';

/// Biblioteca: Favoritos / Baixados / Histórico / Coleções.
/// Coleções prontas abrem o Explorar já com a busca da coleção.
class LibraryScreen extends StatelessWidget {
  final VoidCallback? onExplore;
  const LibraryScreen({super.key, this.onExplore});

  @override
  Widget build(BuildContext context) {
    return DefaultTabController(
      length: 4,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Biblioteca'),
          bottom: const TabBar(
            isScrollable: true,
            tabAlignment: TabAlignment.start,
            tabs: [
              Tab(text: 'Favoritos'),
              Tab(text: 'Baixados'),
              Tab(text: 'Histórico'),
              Tab(text: 'Coleções'),
            ],
          ),
        ),
        body: TabBarView(
          children: [
            FavoritesScreen(embedded: true, onExplore: onExplore),
            const _DownloadsTab(),
            const _HistoryTab(),
            const _CollectionsTab(),
          ],
        ),
      ),
    );
  }
}

/// Coleções prontas: cada uma roda a busca correspondente no Explorar.
class _CollectionsTab extends StatelessWidget {
  const _CollectionsTab();

  static const List<(String, String, String, IconData)> _collections = [
    (
      'Noite chuvosa',
      'Ruas molhadas, neon e chuva na cidade',
      'rain night city',
      Icons.nights_stay_outlined,
    ),
    (
      'Paisagens do Brasil',
      'Praias, serras e cidades do Brasil',
      'brazil landscape',
      Icons.landscape_outlined,
    ),
    (
      'Minimalismo geométrico',
      'Formas simples e cores planas',
      'minimal geometric',
      Icons.category_outlined,
    ),
    (
      'Fotos espaciais',
      'Nebulosas, galáxias e estrelas',
      'space nebula galaxy',
      Icons.rocket_launch_outlined,
    ),
  ];

  @override
  Widget build(BuildContext context) {
    return ListView.separated(
      padding: const EdgeInsets.fromLTRB(16, 12, 16, 16),
      itemCount: _collections.length,
      separatorBuilder: (_, __) => const SizedBox(height: 12),
      itemBuilder: (context, i) {
        final (name, desc, query, icon) = _collections[i];
        return Card(
          child: ListTile(
            leading: Container(
              width: 44,
              height: 44,
              decoration: BoxDecoration(
                color: VistaraMuralisTheme.accent.withOpacity(0.15),
                borderRadius: BorderRadius.circular(12),
              ),
              child: Icon(icon, color: VistaraMuralisTheme.accentSoft),
            ),
            title: Text(name),
            subtitle: Text(desc),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => Navigator.of(context).push(
              MaterialPageRoute(
                builder: (_) => ExploreScreen(initialQuery: query),
              ),
            ),
          ),
        );
      },
    );
  }
}

/// Histórico de wallpapers aplicados pelo app.
class _HistoryTab extends StatefulWidget {
  const _HistoryTab();

  @override
  State<_HistoryTab> createState() => _HistoryTabState();
}

class _HistoryTabState extends State<_HistoryTab> {
  final _store = HistoryStore();
  List<({Wallpaper wallpaper, DateTime appliedAt})> _items = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final items = await _store.load();
    if (!mounted) return;
    setState(() {
      _items = items;
      _loading = false;
    });
  }

  String _formatDate(DateTime d) {
    final day = d.day.toString().padLeft(2, '0');
    final month = d.month.toString().padLeft(2, '0');
    final hour = d.hour.toString().padLeft(2, '0');
    final minute = d.minute.toString().padLeft(2, '0');
    return '$day/$month/${d.year} às $hour:$minute';
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_items.isEmpty) {
      return const Center(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.history, size: 48,
                  color: VistaraMuralisTheme.textSecondary),
              SizedBox(height: 16),
              Text(
                'Nenhum wallpaper aplicado ainda',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              SizedBox(height: 8),
              Text(
                'Os wallpapers que você aplicar vão aparecer aqui.',
                textAlign: TextAlign.center,
                style: TextStyle(color: VistaraMuralisTheme.textSecondary),
              ),
            ],
          ),
        ),
      );
    }
    return Column(
      children: [
        Align(
          alignment: Alignment.centerRight,
          child: TextButton.icon(
            onPressed: () async {
              await _store.clear();
              await _load();
            },
            icon: const Icon(Icons.delete_outline, size: 18),
            label: const Text('Limpar histórico'),
          ),
        ),
        Expanded(
          child: ListView.separated(
            padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
            itemCount: _items.length,
            separatorBuilder: (_, __) => const SizedBox(height: 8),
            itemBuilder: (context, i) {
              final entry = _items[i];
              final w = entry.wallpaper;
              return Card(
                child: ListTile(
                  leading: ClipRRect(
                    borderRadius: BorderRadius.circular(8),
                    child: CachedNetworkImage(
                      imageUrl: w.thumbUrl,
                      width: 48,
                      height: 48,
                      fit: BoxFit.cover,
                      placeholder: (_, __) => Container(
                        width: 48,
                        height: 48,
                        color: VistaraMuralisTheme.surface,
                      ),
                      errorWidget: (_, __, ___) => Container(
                        width: 48,
                        height: 48,
                        color: VistaraMuralisTheme.card,
                        child: const Icon(Icons.broken_image, size: 20),
                      ),
                    ),
                  ),
                  title: Text(
                    w.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  subtitle: Text(
                    '${w.sourceLabel} • ${_formatDate(entry.appliedAt)}',
                  ),
                  trailing: const Icon(Icons.chevron_right),
                  onTap: () async {
                    await Navigator.of(context).push(
                      MaterialPageRoute(
                        builder: (_) => DetailScreen(wallpaper: w),
                      ),
                    );
                    await _load();
                  },
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}

/// Arquivos baixados em Downloads/Vistara Muralis/.
class _DownloadsTab extends StatefulWidget {
  const _DownloadsTab();

  @override
  State<_DownloadsTab> createState() => _DownloadsTabState();
}

class _DownloadsTabState extends State<_DownloadsTab> {
  List<File> _files = [];
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<Directory> _downloadsDirectory() async {
    final downloads = await getDownloadsDirectory();
    if (downloads != null) return downloads;
    final external = await getExternalStorageDirectory();
    if (external != null) return external;
    return getApplicationDocumentsDirectory();
  }

  Future<void> _load() async {
    try {
      final downloads = await _downloadsDirectory();
      final dir = Directory('${downloads.path}/Vistara Muralis');
      if (!await dir.exists()) {
        if (mounted) setState(() => _loading = false);
        return;
      }
      final files = await dir
          .list()
          .where((e) => e is File)
          .cast<File>()
          .toList();
      files.sort(
        (a, b) => b.lastModifiedSync().compareTo(a.lastModifiedSync()),
      );
      if (!mounted) return;
      setState(() {
        _files = files;
        _loading = false;
      });
    } catch (_) {
      if (mounted) setState(() => _loading = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_files.isEmpty) {
      return const Center(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(Icons.download_done, size: 48,
                  color: VistaraMuralisTheme.textSecondary),
              SizedBox(height: 16),
              Text(
                'Nenhum download ainda',
                style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold),
              ),
              SizedBox(height: 8),
              Text(
                'Use o botão Baixar no detalhe de um wallpaper.\nOs arquivos ficam em Downloads/Vistara Muralis/.',
                textAlign: TextAlign.center,
                style: TextStyle(color: VistaraMuralisTheme.textSecondary),
              ),
            ],
          ),
        ),
      );
    }
    return RefreshIndicator(
      onRefresh: _load,
      child: GridView.builder(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 16),
        gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
          crossAxisCount: 2,
          mainAxisSpacing: 12,
          crossAxisSpacing: 12,
          childAspectRatio: 9 / 16,
        ),
        itemCount: _files.length,
        itemBuilder: (context, i) {
          final file = _files[i];
          return GestureDetector(
            onTap: () async {
              await Navigator.of(context).push(
                MaterialPageRoute(
                  builder: (_) => _DownloadedDetail(file: file),
                ),
              );
              await _load();
            },
            child: ClipRRect(
              borderRadius: BorderRadius.circular(16),
              child: Image.file(file, fit: BoxFit.cover),
            ),
          );
        },
      ),
    );
  }
}

/// Visualização de um arquivo baixado: aplicar ou excluir.
class _DownloadedDetail extends StatefulWidget {
  final File file;
  const _DownloadedDetail({required this.file});

  @override
  State<_DownloadedDetail> createState() => _DownloadedDetailState();
}

class _DownloadedDetailState extends State<_DownloadedDetail> {
  bool _busy = false;

  void _snack(String message) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(message)),
    );
  }

  Future<void> _applySheet() async {
    final location = await showModalBottomSheet<int>(
      context: context,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(8, 8, 8, 24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Padding(
                padding: EdgeInsets.fromLTRB(16, 8, 16, 4),
                child: Text(
                  'Aplicar wallpaper',
                  style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
                ),
              ),
              _DownloadedApplyOption(
                icon: Icons.home_outlined,
                title: 'Tela inicial',
                value: WallpaperManagerFlutter.homeScreen,
              ),
              _DownloadedApplyOption(
                icon: Icons.lock_outline,
                title: 'Tela de bloqueio',
                value: WallpaperManagerFlutter.lockScreen,
              ),
              _DownloadedApplyOption(
                icon: Icons.wallpaper,
                title: 'Ambas',
                value: WallpaperManagerFlutter.bothScreens,
              ),
            ],
          ),
        ),
      ),
    );
    if (location == null || _busy) return;
    setState(() => _busy = true);
    try {
      final ok =
          await WallpaperManagerFlutter().setWallpaper(widget.file, location);
      _snack(ok ? 'Wallpaper aplicado ✓' : 'Não foi possível aplicar.');
    } catch (e) {
      _snack('Falha ao aplicar: $e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _delete() async {
    try {
      await widget.file.delete();
      if (!mounted) return;
      Navigator.of(context).pop();
    } catch (e) {
      _snack('Falha ao excluir: $e');
    }
  }

  @override
  Widget build(BuildContext context) {
    final name = widget.file.path.split('/').last;
    return Scaffold(
      appBar: AppBar(title: Text(name)),
      body: Center(
        child: Image.file(widget.file, fit: BoxFit.contain),
      ),
      bottomNavigationBar: SafeArea(
        child: Container(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
          decoration: const BoxDecoration(
            color: VistaraMuralisTheme.background,
            border: Border(
              top: BorderSide(color: VistaraMuralisTheme.cardBorder),
            ),
          ),
          child: _busy
              ? const SizedBox(
                  height: 52,
                  child: Center(child: CircularProgressIndicator()),
                )
              : Row(
                  children: [
                    Expanded(
                      child: FilledButton.icon(
                        onPressed: _applySheet,
                        icon: const Icon(Icons.wallpaper),
                        label: const Text('Aplicar'),
                      ),
                    ),
                    const SizedBox(width: 12),
                    IconButton.outlined(
                      onPressed: _delete,
                      tooltip: 'Excluir arquivo',
                      icon: const Icon(Icons.delete_outline),
                    ),
                  ],
                ),
        ),
      ),
    );
  }
}

class _DownloadedApplyOption extends StatelessWidget {
  final IconData icon;
  final String title;
  final int value;

  const _DownloadedApplyOption({
    required this.icon,
    required this.title,
    required this.value,
  });

  @override
  Widget build(BuildContext context) {
    return ListTile(
      leading: Container(
        width: 44,
        height: 44,
        decoration: BoxDecoration(
          color: VistaraMuralisTheme.accent.withOpacity(0.15),
          borderRadius: BorderRadius.circular(12),
        ),
        child: Icon(icon, color: VistaraMuralisTheme.accentSoft),
      ),
      title: Text(title),
      trailing: const Icon(Icons.chevron_right),
      onTap: () => Navigator.pop(context, value),
    );
  }
}
