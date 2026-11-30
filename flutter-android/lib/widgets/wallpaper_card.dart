import 'package:cached_network_image/cached_network_image.dart';
import 'package:flutter/material.dart';
import '../models/wallpaper.dart';
import '../services/favorites_service.dart';
import '../theme.dart';

/// Card de wallpaper compartilhado por Home, Explorar, Biblioteca e
/// Favoritos, para as grades serem idênticas: cantos arredondados (16),
/// selo da fonte no topo-esquerda, selo de resolução embaixo e
/// coração de favorito no topo-direita. Toque abre o detalhe;
/// toque longo favorita/desfavorita. O estado de favorito é lido
/// e alternado aqui dentro.
class WallpaperCard extends StatefulWidget {
  final Wallpaper item;
  final VoidCallback onTap;
  final ValueChanged<bool>? onFavoriteChanged;

  const WallpaperCard({
    super.key,
    required this.item,
    required this.onTap,
    this.onFavoriteChanged,
  });

  @override
  State<WallpaperCard> createState() => _WallpaperCardState();
}

class _WallpaperCardState extends State<WallpaperCard> {
  final _favorites = FavoritesService();
  bool _isFavorite = false;

  @override
  void initState() {
    super.initState();
    _favorites.isFavorite(widget.item.id).then((v) {
      if (mounted) setState(() => _isFavorite = v);
    });
  }

  Future<void> _toggleFavorite() async {
    await _favorites.toggle(widget.item);
    final fav = await _favorites.isFavorite(widget.item.id);
    if (!mounted) return;
    setState(() => _isFavorite = fav);
    widget.onFavoriteChanged?.call(fav);
  }

  @override
  Widget build(BuildContext context) {
    final item = widget.item;
    return GestureDetector(
      onTap: widget.onTap,
      onLongPress: _toggleFavorite,
      child: Hero(
        tag: item.id,
        child: ClipRRect(
          borderRadius: BorderRadius.circular(16),
          child: Stack(
            children: [
              AspectRatio(
                aspectRatio: item.aspectRatio,
                child: CachedNetworkImage(
                  imageUrl: item.thumbUrl,
                  fit: BoxFit.cover,
                  placeholder: (_, __) => Container(
                    color: VistaraMuralisTheme.surface,
                    child: const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                  ),
                  errorWidget: (_, __, ___) => Container(
                    color: VistaraMuralisTheme.card,
                    child: const Center(
                      child: Icon(
                        Icons.broken_image,
                        color: Colors.grey,
                        size: 32,
                      ),
                    ),
                  ),
                ),
              ),
              // Selo da fonte.
              Positioned(
                left: 8,
                top: 8,
                child: _Badge(text: item.sourceLabel),
              ),
              // Coração de favorito.
              Positioned(
                right: 8,
                top: 8,
                child: GestureDetector(
                  onTap: _toggleFavorite,
                  child: Container(
                    width: 32,
                    height: 32,
                    decoration: BoxDecoration(
                      color: Colors.black.withOpacity(0.6),
                      shape: BoxShape.circle,
                    ),
                    child: Icon(
                      _isFavorite ? Icons.favorite : Icons.favorite_border,
                      color: _isFavorite ? Colors.redAccent : Colors.white,
                      size: 18,
                    ),
                  ),
                ),
              ),
              // Selo de resolução.
              if (item.resolutionLabel != null)
                Positioned(
                  left: 8,
                  bottom: 8,
                  child: _Badge(text: item.resolutionLabel!),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _Badge extends StatelessWidget {
  final String text;
  const _Badge({required this.text});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: Colors.black.withOpacity(0.7),
        borderRadius: BorderRadius.circular(8),
      ),
      child: Text(
        text,
        style: const TextStyle(
          fontSize: 11,
          color: Colors.white,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}
