import 'package:flutter/material.dart';
import 'package:workmanager/workmanager.dart';
import 'screens/home_screen.dart';
import 'screens/reddit_screen.dart';
import 'screens/favorites_screen.dart';
import 'screens/settings_screen.dart';
import 'services/daily_service.dart';
import 'theme.dart';

/// Callback do WorkManager (roda num isolate separado, em segundo plano).
/// Precisa ser top-level e ter o pragma para não ser removido pelo
/// tree-shaking. Só tenta a troca do dia; falha silenciosa não quebra nada.
@pragma('vm:entry-point')
void callbackDispatcher() {
  Workmanager().executeTask((task, inputData) async {
    WidgetsFlutterBinding.ensureInitialized();
    try {
      await DailyService().maybeApplyDaily();
    } catch (_) {
      // Sem rede, API fora ou plugin indisponível: tenta na próxima vez.
    }
    return Future.value(true);
  });
}

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Troca automática diária em segundo plano (a cada 24h, com rede).
  // O Android pode atrasar a tarefa por otimização de bateria — por
  // isso a troca também é verificada toda vez que o app abre
  // (HomeShell), que é o caminho confiável.
  try {
    await Workmanager().initialize(callbackDispatcher, isInDebugMode: false);
    await Workmanager().registerPeriodicTask(
      'vistara-muralis-daily',
      'vistara-muralis-daily-wallpaper',
      frequency: const Duration(hours: 24),
      constraints: Constraints(networkType: NetworkType.connected),
      existingWorkPolicy: ExistingPeriodicWorkPolicy.keep,
    );
  } catch (_) {
    // WorkManager indisponível (ex.: em testes): a verificação na
    // abertura do app continua funcionando.
  }
  runApp(const VistaraMuralisApp());
}

class VistaraMuralisApp extends StatelessWidget {
  const VistaraMuralisApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Vistara Muralis',
      debugShowCheckedModeBanner: false,
      theme: VistaraMuralisTheme.dark,
      darkTheme: VistaraMuralisTheme.dark,
      themeMode: ThemeMode.dark,
      home: const SplashScreen(),
    );
  }
}

/// Splash com o logo em gradiente violeta e o nome Vistara Muralis.
class SplashScreen extends StatefulWidget {
  const SplashScreen({super.key});

  @override
  State<SplashScreen> createState() => _SplashScreenState();
}

class _SplashScreenState extends State<SplashScreen> {
  @override
  void initState() {
    super.initState();
    Future.delayed(const Duration(milliseconds: 1200), () {
      if (!mounted) return;
      Navigator.of(context).pushReplacement(
        MaterialPageRoute(builder: (_) => const HomeShell()),
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: Colors.black,
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Container(
              width: 96,
              height: 96,
              decoration: BoxDecoration(
                gradient: const LinearGradient(
                  colors: [VistaraMuralisTheme.accent, VistaraMuralisTheme.accentDeep],
                  begin: Alignment.topLeft,
                  end: Alignment.bottomRight,
                ),
                borderRadius: BorderRadius.circular(28),
                boxShadow: [
                  BoxShadow(
                    color: VistaraMuralisTheme.accent.withOpacity(0.4),
                    blurRadius: 24,
                    offset: const Offset(0, 8),
                  ),
                ],
              ),
              child: const Icon(
                Icons.wallpaper,
                size: 52,
                color: Colors.white,
              ),
            ),
            const SizedBox(height: 24),
            const Text(
              'Vistara Muralis',
              style: TextStyle(
                fontSize: 36,
                fontWeight: FontWeight.bold,
                color: Colors.white,
                letterSpacing: 1.2,
              ),
            ),
            const SizedBox(height: 8),
            const Text(
              'Wallpapers em alta qualidade',
              style: TextStyle(fontSize: 14, color: Color(0xFFA1A1AA)),
            ),
            const SizedBox(height: 32),
            const SizedBox(
              width: 24,
              height: 24,
              child: CircularProgressIndicator(strokeWidth: 2),
            ),
          ],
        ),
      ),
    );
  }
}

class HomeShell extends StatefulWidget {
  const HomeShell({super.key});

  @override
  State<HomeShell> createState() => _HomeShellState();
}

class _HomeShellState extends State<HomeShell> {
  int _index = 0;
  late final List<Widget> _pages;

  @override
  void initState() {
    super.initState();
    _pages = [
      const HomeScreen(),
      const RedditScreen(),
      FavoritesScreen(onExplore: () => setState(() => _index = 0)),
      const SettingsScreen(),
    ];
    // Verificação da troca diária na abertura do app: caminho confiável
    // da troca automática (o WorkManager pode atrasar por bateria).
    // Só aplica se estiver ligada e ainda não trocou hoje.
    DailyService().maybeApplyDaily().catchError((_) => null);
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: IndexedStack(index: _index, children: _pages),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.explore_outlined),
            selectedIcon: Icon(Icons.explore),
            label: 'Explorar',
          ),
          NavigationDestination(
            // Não há ícone de marca do Reddit no Material Icons.
            icon: Icon(Icons.forum_outlined),
            selectedIcon: Icon(Icons.forum),
            label: 'Reddit',
          ),
          NavigationDestination(
            icon: Icon(Icons.favorite_border),
            selectedIcon: Icon(Icons.favorite),
            label: 'Favoritos',
          ),
          NavigationDestination(
            icon: Icon(Icons.settings_outlined),
            selectedIcon: Icon(Icons.settings),
            label: 'Configurações',
          ),
        ],
      ),
    );
  }
}
