import 'package:flutter_test/flutter_test.dart';
import 'package:wallora/models/wallpaper.dart';
import 'package:wallora/styles.dart';

void main() {
  test('Wallpaper serializa e desserializa (favoritos)', () {
    const w = Wallpaper(
      id: 'wallhaven:abc',
      title: 'Teste',
      author: 'Wallhaven',
      source: 'wallhaven',
      sourceLabel: 'Wallhaven',
      thumbUrl: 'https://example.com/t.jpg',
      mediumUrl: 'https://example.com/m.jpg',
      fullUrl: 'https://example.com/f.jpg',
      width: 1920,
      height: 1080,
    );
    expect(w.resolutionLabel, '1920x1080');
    final restored = Wallpaper.fromJson(w.toJson());
    expect(restored.id, w.id);
    expect(restored.fullUrl, w.fullUrl);
  });

  test('Estilos cobrem os 15 estilos pedidos', () {
    expect(WalloraStyles.all.length, 15);
    expect(
      WalloraStyles.all.map((s) => s.label).toList(),
      containsAll([
        'Todos',
        'Natureza',
        'Cidade',
        'Abstrato',
        'Espaço',
        'Minimalista',
        'Anime',
        'Animais',
        'Carros',
        'Praia e Mar',
        'Montanhas',
        'AMOLED',
        'Flores',
        'Arquitetura',
        'Tecnologia',
      ]),
    );
  });

  test('Busca por texto vence o estilo', () {
    final style = WalloraStyles.byId('natureza');
    expect(
      WalloraStyles.queryFor(
        searchText: 'gato',
        style: style,
        source: 'wallhaven',
      ),
      'gato',
    );
    expect(
      WalloraStyles.queryFor(
        searchText: '',
        style: style,
        source: 'wallhaven',
      ),
      'nature',
    );
  });
}
