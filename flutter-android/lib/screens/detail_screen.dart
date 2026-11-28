import 'package:cached_network_image/cached_network_image.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';
import '../models/wallpaper.dart';
import '../services/favorites_service.dart';
import '../services/wallpaper_service.dart';
import '../styles.dart';
import '../theme.dart';

/// Detalhe: Hero em tela cheia com AppBar transparente, informações
/// em hierarquia clara e barra inferior fixa com Aplicar / Baixar /
/// Favoritar. A resolução do aparelho é lida aqui (MediaQuery +
/// devicePixelRatio) e passada ao WallpaperService, que escolhe a
/// maior variante.
class DetailScreen extends StatefulWidget {
  final Wallpaper wallpaper;
  const DetailScreen({super.key, required this.wallpaper});

  @override
  State<DetailScreen> createState() => _DetailScreenState();
}

class _DetailScreenState extends State<DetailScreen> {
  final _favorites = FavoritesService();
  final _wallpaperService = WallpaperService();
  bool _isFavorite = false;
  bool _busy = false;

  @override
  void initState() {
    super.initState();
    _favorites.isFavorite(widget.wallpaper.id).then((v) {
      if (mounted) setState(() => _isFavorite = v);
    });
  }

  (double, double) _devicePixels(BuildContext context) {
    final media = MediaQuery.of(context);
    return (
      media.size.width * media.devicePixelRatio,
      media.size.height * media.devicePixelRatio,
    );
  }

  Future<DownloadQuality> _quality() async {
    final stored = await SettingsStore.getQuality();
    return DownloadQuality.fromStorage(stored);
  }

  void _snack(String message, {bool success = false}) {
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Row(
          children: [
            if (success)
              const Icon(
                Icons.check_circle,
                color: VistaraMuralisTheme.success,
                size: 20,
              ),
            if (success) const SizedBox(width: 8),
            Expanded(child: Text(message)),
          ],
        ),
        action: SnackBarAction(
          label: 'OK',
          onPressed: () =>
              ScaffoldMessenger.of(context).hideCurrentSnackBar(),
        ),
      ),
    );
  }

  Future<void> _download() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      final (w, h) = _devicePixels(context);
      final path = await _wallpaperService.saveToGallery(
        widget.wallpaper,
        devicePixelWidth: w,
        devicePixelHeight: h,
        quality: await _quality(),
      );
      _snack('Salvo em $path', success: true);
    } catch (e) {
      _snack('Falha ao baixar: $e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  /// Escolha do destino num BottomSheet; depois aplica.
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
                  'Aplicar como',
                  style: TextStyle(
                    fontSize: 18,
                    fontWeight: FontWeight.bold,
                  ),
                ),
              ),
              const Padding(
                padding: EdgeInsets.fromLTRB(16, 0, 16, 12),
                child: Text(
                  'Escolha onde o wallpaper será aplicado.',
                  style: TextStyle(color: VistaraMuralisTheme.textSecondary),
                ),
              ),
              _ApplyOption(
                icon: Icons.home_outlined,
                title: 'Tela inicial',
                subtitle: 'Fundo da tela principal',
                value: WallpaperLocation.home,
              ),
              _ApplyOption(
                icon: Icons.lock_outline,
                title: 'Tela de bloqueio',
                subtitle: 'Fundo da tela de bloqueio',
                value: WallpaperLocation.lock,
              ),
              _ApplyOption(
                icon: Icons.wallpaper,
                title: 'Ambas',
                subtitle: 'Tela inicial e de bloqueio',
                value: WallpaperLocation.both,
              ),
            ],
          ),
        ),
      ),
    );
    if (location == null || _busy) return;
    setState(() => _busy = true);
    try {
      final (w, h) = _devicePixels(context);
      final ok = await _wallpaperService.apply(
        widget.wallpaper,
        devicePixelWidth: w,
        devicePixelHeight: h,
        quality: await _quality(),
        location: location,
      );
      _snack(
        ok ? 'Wallpaper aplicado ✓' : 'Não foi possível aplicar.',
        success: ok,
      );
    } catch (e) {
      _snack('Falha ao aplicar: $e');
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _toggleFavorite() async {
    await _favorites.toggle(widget.wallpaper);
    final fav = await _favorites.isFavorite(widget.wallpaper.id);
    if (mounted) setState(() => _isFavorite = fav);
  }

  Future<void> _openSource() async {
    final url = widget.wallpaper.pageUrl;
    if (url == null || url.isEmpty) return;
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) {
      await launchUrl(uri, mode: LaunchMode.externalApplication);
    }
  }

  @override
  Widget build(BuildContext context) {
    final w = widget.wallpaper;
    final (dw, dh) = _devicePixels(context);
    return Scaffold(
      extendBodyBehindAppBar: true,
      appBar: AppBar(
        backgroundColor: Colors.transparent,
        elevation: 0,
        systemOverlayStyle: SystemUiOverlayStyle.light,
        actions: [
          _CircleIconButton(
            icon: _isFavorite ? Icons.favorite : Icons.favorite_border,
            color: _isFavorite ? Colors.redAccent : Colors.white,
            tooltip: 'Favoritar',
            onPressed: _toggleFavorite,
          ),
          if (w.pageUrl != null)
            _CircleIconButton(
              icon: Icons.open_in_new,
              color: Colors.white,
              tooltip: 'Abrir fonte/autor',
              onPressed: _openSource,
            ),
          const SizedBox(width: 8),
        ],
      ),
      body: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Hero(
              tag: w.id,
              child: Container(
                color: Colors.black,
                child: CachedNetworkImage(
                  imageUrl: w.mediumUrl.isNotEmpty ? w.mediumUrl : w.fullUrl,
                  fit: BoxFit.contain,
                  placeholder: (_, __) => const SizedBox(
                    height: 420,
                    child: Center(child: CircularProgressIndicator()),
                  ),
                  errorWidget: (_, __, ___) => Container(
                    color: VistaraMuralisTheme.card,
                    height: 420,
                    child: const Center(
                      child: Icon(Icons.broken_image, color: Colors.grey),
                    ),
                  ),
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.fromLTRB(20, 20, 20, 24),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    w.title,
                    style: const TextStyle(
                      fontSize: 22,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                  const SizedBox(height: 12),
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      if (w.resolutionLabel != null)
                        Chip(
                          avatar: const Icon(Icons.image, size: 16),
                          label: Text(w.resolutionLabel!),
                        ),
                      Chip(
                        avatar: const Icon(Icons.public, size: 16),
                        label: Text(w.sourceLabel),
                      ),
                      if (w.subreddit != null)
                        Chip(
                          avatar: const Icon(Icons.forum, size: 16),
                          label: Text('r/${w.subreddit}'),
                        ),
                    ],
                  ),
                  const SizedBox(height: 16),
                  Card(
                    child: Padding(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 16,
                        vertical: 8,
                      ),
                      child: Column(
                        children: [
                          _infoRow(
                            Icons.person_outline,
                            'Autor',
                            w.author,
                          ),
                          const Divider(),
                          _infoRow(
                            Icons.public,
                            'Fonte',
                            w.sourceLabel,
                          ),
                          if (w.subreddit != null) ...[
                            const Divider(),
                            _infoRow(
                              Icons.forum,
                              'Subreddit',
                              'r/${w.subreddit}',
                            ),
                          ],
                          const Divider(),
                          _infoRow(
                            Icons.image_outlined,
                            'Resolução da imagem',
                            w.resolutionLabel ??
                                'não informada pela fonte',
                          ),
                          const Divider(),
                          _infoRow(
                            Icons.phone_android,
                            'Resolução do aparelho',
                            '${dw.round()} x ${dh.round()} px',
                          ),
                        ],
                      ),
                    ),
                  ),
                  if (w.tags.isNotEmpty) ...[
                    const SizedBox(height: 16),
                    Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: w.tags
                          .take(10)
                          .map((t) => Chip(label: Text(t)))
                          .toList(),
                    ),
                  ],
                  const SizedBox(height: 16),
                  const Text(
                    'O download e a aplicação usam a maior variante que a fonte oferece para a resolução do seu aparelho.',
                    style: TextStyle(
                      fontSize: 12,
                      color: VistaraMuralisTheme.textSecondary,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
      bottomNavigationBar: SafeArea(
        child: Container(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
          decoration: const BoxDecoration(
            color: VistaraMuralisTheme.background,
            border: Border(top: BorderSide(color: VistaraMuralisTheme.cardBorder)),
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
                      onPressed: _download,
                      tooltip: 'Baixar',
                      icon: const Icon(Icons.download),
                    ),
                    const SizedBox(width: 8),
                    IconButton.outlined(
                      onPressed: _toggleFavorite,
                      tooltip: 'Favoritar',
                      icon: Icon(
                        _isFavorite
                            ? Icons.favorite
                            : Icons.favorite_border,
                        color: _isFavorite ? Colors.redAccent : null,
                      ),
                    ),
                  ],
                ),
        ),
      ),
    );
  }

  Widget _infoRow(IconData icon, String label, String value) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 36,
            height: 36,
            decoration: BoxDecoration(
              color: VistaraMuralisTheme.accent.withOpacity(0.15),
              borderRadius: BorderRadius.circular(10),
            ),
            child: Icon(icon, size: 18, color: VistaraMuralisTheme.accentSoft),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  label,
                  style: const TextStyle(
                    fontSize: 12,
                    color: VistaraMuralisTheme.textSecondary,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  value,
                  style: const TextStyle(fontSize: 15, color: Colors.white),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Botão de ação redondo sobre a foto (AppBar transparente).
class _CircleIconButton extends StatelessWidget {
  final IconData icon;
  final Color color;
  final String tooltip;
  final VoidCallback onPressed;

  const _CircleIconButton({
    required this.icon,
    required this.color,
    required this.tooltip,
    required this.onPressed,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(right: 4),
      decoration: BoxDecoration(
        color: Colors.black.withOpacity(0.55),
        shape: BoxShape.circle,
      ),
      child: IconButton(
        icon: Icon(icon, color: color),
        tooltip: tooltip,
        onPressed: onPressed,
      ),
    );
  }
}

/// Uma opção do BottomSheet "Aplicar como".
class _ApplyOption extends StatelessWidget {
  final IconData icon;
  final String title;
  final String subtitle;
  final int value;

  const _ApplyOption({
    required this.icon,
    required this.title,
    required this.subtitle,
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
      subtitle: Text(subtitle),
      trailing: const Icon(Icons.chevron_right),
      onTap: () => Navigator.pop(context, value),
    );
  }
}
