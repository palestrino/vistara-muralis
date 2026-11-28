import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';
import '../models/wallpaper.dart';

/// Favoritos persistidos em SharedPreferences como JSON.
class FavoritesService {
  static const String _key = 'vistara-muralis_favorites_v1';

  Future<List<Wallpaper>> load() async {
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_key);
    if (raw == null || raw.isEmpty) return [];
    try {
      final list = jsonDecode(raw) as List<dynamic>;
      return list
          .map((e) => Wallpaper.fromJson(e as Map<String, dynamic>))
          .toList();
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

/// Subreddits salvos (tela Reddit) — SharedPreferences.
class SubredditStore {
  static const String _key = 'vistara-muralis_subreddits_v1';
  static const List<String> defaults = [
    'wallpapers',
    'wallpaper',
    'EarthPorn',
    'Animewallpaper',
    'MobileWallpaper',
    'amoledbackgrounds',
    'DesktopWallpaper',
    'wallpapers4k',
  ];

  static Future<List<String>> load() async {
    final prefs = await SharedPreferences.getInstance();
    final list = prefs.getStringList(_key);
    if (list == null || list.isEmpty) return List.of(defaults);
    return list;
  }

  static Future<void> save(List<String> subs) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setStringList(_key, subs);
  }
}

/// Chaves e preferências (Configurações) — SharedPreferences.
class SettingsStore {
  static const String unsplashKey = 'vistara-muralis_unsplash_key';
  static const String pexelsKey = 'vistara-muralis_pexels_key';
  static const String qualityKey = 'vistara-muralis_quality';

  static Future<String?> getUnsplashKey() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(unsplashKey);
  }

  static Future<String?> getPexelsKey() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(pexelsKey);
  }

  static Future<void> setUnsplashKey(String value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(unsplashKey, value.trim());
  }

  static Future<void> setPexelsKey(String value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(pexelsKey, value.trim());
  }

  static Future<String> getQuality() async {
    final prefs = await SharedPreferences.getInstance();
    return prefs.getString(qualityKey) ?? 'auto';
  }

  static Future<void> setQuality(String value) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(qualityKey, value);
  }
}
