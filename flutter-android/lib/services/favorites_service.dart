import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/wallpaper.dart';

/// Fontes removidas do app (só Bing, Wallhaven e NASA APOD ficam).
/// Favoritos e histórico salvos com essas fontes são descartados
/// na leitura — os demais itens são preservados.
const Set<String> removedSources = {'reddit', 'openverse', 'unsplash', 'pexels'};

/// Favoritos persistidos em SharedPreferences como JSON.
///
/// Leitura tolerante: um item corrompido ou de fonte removida é
/// descartado sem esvaziar a lista inteira; quando algo é
/// descartado, a lista limpa é regravada.
class FavoritesService {
  static const String _key = 'vistara-muralis_favorites_v1';

  Future<List<Wallpaper>> load() async {
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_key);
    if (raw == null || raw.isEmpty) return [];
    try {
      final list = jsonDecode(raw) as List<dynamic>;
      final items = <Wallpaper>[];
      var dropped = false;
      for (final e in list) {
        try {
          final w = Wallpaper.fromJson(e as Map<String, dynamic>);
          if (removedSources.contains(w.source)) {
            dropped = true;
            continue;
          }
          items.add(w);
        } catch (_) {
          dropped = true;
        }
      }
      if (dropped) {
        await prefs.setString(
          _key,
          jsonEncode(items.map((w) => w.toJson()).toList()),
        );
      }
      return items;
    } catch (_) {
      return [];
    }
  }

  Future<bool> isFavorite(String id) async {
    final items = await load();
    return items.any((w) => w.id == id);
  }

  Future<List<Wallpaper>> toggle(Wallpaper wallpaper) async {
    final prefs = await SharedPreferences.getInstance();
    final items = await load();
    if (items.any((w) => w.id == wallpaper.id)) {
      items.removeWhere((w) => w.id == wallpaper.id);
    } else {
      items.insert(0, wallpaper);
    }
    await prefs.setString(
      _key,
      jsonEncode(items.map((w) => w.toJson()).toList()),
    );
    return items;
  }

  Future<void> remove(String id) async {
    final prefs = await SharedPreferences.getInstance();
    final items = await load()..removeWhere((w) => w.id == id);
    await prefs.setString(
      _key,
      jsonEncode(items.map((w) => w.toJson()).toList()),
    );
  }
}

/// Histórico de wallpapers aplicados pelo app (tela Biblioteca).
/// No máximo 50 itens; leitura tolerante igual à dos favoritos.
class HistoryStore {
  static const String _key = 'vistara-muralis_history_v1';
  static const int _maxItems = 50;

  Future<List<({Wallpaper wallpaper, DateTime appliedAt})>> load() async {
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_key);
    if (raw == null || raw.isEmpty) return [];
    try {
      final list = jsonDecode(raw) as List<dynamic>;
      final items = <({Wallpaper wallpaper, DateTime appliedAt})>[];
      for (final e in list) {
        try {
          final m = e as Map<String, dynamic>;
          final w =
              Wallpaper.fromJson(m['wallpaper'] as Map<String, dynamic>);
          if (removedSources.contains(w.source)) continue;
          final at = DateTime.tryParse(m['appliedAt'] as String? ?? '') ??
              DateTime.now();
          items.add((wallpaper: w, appliedAt: at));
        } catch (_) {
          continue;
        }
      }
      return items;
    } catch (_) {
      return [];
    }
  }

  Future<void> add(Wallpaper wallpaper) async {
    final prefs = await SharedPreferences.getInstance();
    final items = await load();
    items.removeWhere((e) => e.wallpaper.id == wallpaper.id);
    items.insert(
      0,
      (wallpaper: wallpaper, appliedAt: DateTime.now()),
    );
    final trimmed = items.take(_maxItems).toList();
    await prefs.setString(
      _key,
      jsonEncode(trimmed
          .map((e) => {
                'wallpaper': e.wallpaper.toJson(),
                'appliedAt': e.appliedAt.toIso8601String(),
              })
          .toList()),
    );
  }

  Future<void> clear() async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove(_key);
  }
}

/// Qualidade de download (Configurações) — SharedPreferences.
/// Chaves antigas de Unsplash/Pexels salvas no aparelho são
/// ignoradas (nunca lidas) e não quebram nada.
class SettingsStore {
  static const String qualityKey = 'vistara-muralis_quality';

  static Future<String> getQuality() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(qualityKey) ?? 'auto';
  }

  static Future<void> setQuality(String value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(qualityKey, value);
  }
}
