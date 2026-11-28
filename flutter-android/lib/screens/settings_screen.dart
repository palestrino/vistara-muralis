import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import '../services/daily_service.dart';
import '../services/favorites_service.dart';
import '../styles.dart';
import '../theme.dart';

/// Configurações: qualidade (segmentado), API keys opcionais
/// (Unsplash/Pexels, com mostrar/ocultar), downloads e sobre.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  final _unsplashController = TextEditingController();
  final _pexelsController = TextEditingController();
  final _nasaController = TextEditingController();
  DownloadQuality _quality = DownloadQuality.auto;
  bool _unsplashObscure = true;
  bool _pexelsObscure = true;
  bool _nasaObscure = true;
  bool _loading = true;

  // Troca automática diária.
  bool _dailyEnabled = false;
  DailySource _dailySource = DailySource.alternate;
  DailyTarget _dailyTarget = DailyTarget.both;
  String? _dailyLastDate;
  String? _dailyLastSource;
  String? _dailyLastTitle;
  bool _dailyBusy = false;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    _unsplashController.text = await SettingsStore.getUnsplashKey() ?? '';
    _pexelsController.text = await SettingsStore.getPexelsKey() ?? '';
    final quality = await SettingsStore.getQuality();
    _nasaController.text = await DailyStore.getNasaApiKey();
    final dailyEnabled = await DailyStore.getEnabled();
    final dailySource = await DailyStore.getSource();
    final dailyTarget = await DailyStore.getTarget();
    final lastDate = await DailyStore.getLastDate();
    final lastSource = await DailyStore.getLastSource();
    final lastTitle = await DailyStore.getLastTitle();
    if (!mounted) return;
    setState(() {
      _quality = DownloadQuality.fromStorage(quality);
      _dailyEnabled = dailyEnabled;
      _dailySource = dailySource;
      _dailyTarget = dailyTarget;
      _dailyLastDate = lastDate;
      _dailyLastSource = lastSource;
      _dailyLastTitle = lastTitle;
      _loading = false;
    });
  }

  Future<void> _refreshDailyStatus() async {
    final lastDate = await DailyStore.getLastDate();
    final lastSource = await DailyStore.getLastSource();
    final lastTitle = await DailyStore.getLastTitle();
    if (!mounted) return;
    setState(() {
      _dailyLastDate = lastDate;
      _dailyLastSource = lastSource;
      _dailyLastTitle = lastTitle;
    });
  }

  Future<void> _applyTodayNow() async {
    setState(() => _dailyBusy = true);
    final result = await DailyService().maybeApplyDaily(force: true);
    if (!mounted) return;
    setState(() => _dailyBusy = false);
    await _refreshDailyStatus();
    if (result == null) {
      _snack('Ative a troca diária para aplicar o de hoje.');
    } else if (result.applied) {
      _snack('Wallpaper de hoje aplicado ✓ (${result.title})');
    } else {
      _snack(result.error ?? 'Não foi possível aplicar o de hoje.');
    }
  }

  String get _dailyStatusText {
    if (_dailyLastDate == null) return 'Nunca trocado.';
    final sourceLabel = _dailyLastSource == 'nasa'
        ? 'NASA APOD'
        : _dailyLastSource == 'bing'
            ? 'Bing do dia'
            : _dailyLastSource ?? '';
    final title = (_dailyLastTitle ?? '').isEmpty
        ? ''
        : ' • ${_dailyLastTitle!}';
    return 'Última troca: ${_dailyLastDate!} • $sourceLabel$title';
  }

  @override
  void dispose() {
    _unsplashController.dispose();
    _pexelsController.dispose();
    _nasaController.dispose();
    super.dispose();
  }

  void _snack(String message) {
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(message),
        action: SnackBarAction(
          label: 'OK',
          onPressed: () =>
              ScaffoldMessenger.of(context).hideCurrentSnackBar(),
        ),
      ),
    );
  }

  Future<void> _openUrl(String url) async {
    final uri = Uri.parse(url);
    if (await canLaunchUrl(uri)) {
      await launchUrl(uri, mode: LaunchMode.externalApplication);
    }
  }

  String get _qualityDescription => switch (_quality) {
        DownloadQuality.auto =>
          'Usa a maior variante que cubra a resolução do aparelho.',
        DownloadQuality.original => 'Sempre o arquivo original da fonte.',
        DownloadQuality.dataSaver => 'Usa a variante média (menos dados).',
      };

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Scaffold(
        body: Center(child: CircularProgressIndicator()),
      );
    }
    return Scaffold(
      appBar: AppBar(
        title: const Text('Configurações'),
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
        children: [
          const _SectionTitle('Qualidade'),
          SizedBox(
            width: double.infinity,
            child: SegmentedButton<DownloadQuality>(
              segments: const [
                ButtonSegment(
                  value: DownloadQuality.auto,
                  label: Text('Automática'),
                ),
                ButtonSegment(
                  value: DownloadQuality.original,
                  label: Text('Original'),
                ),
                ButtonSegment(
                  value: DownloadQuality.dataSaver,
                  label: Text('Economia'),
                ),
              ],
              selected: {_quality},
              showSelectedIcon: false,
              onSelectionChanged: (sel) async {
                await SettingsStore.setQuality(sel.first.storageValue);
                setState(() => _quality = sel.first);
              },
            ),
          ),
          const SizedBox(height: 8),
          Text(
            _qualityDescription,
            style: const TextStyle(color: VistaraMuralisTheme.textSecondary),
          ),
          const _SectionTitle('Troca automática diária'),
          Card(
            child: SwitchListTile(
              title: const Text('Trocar wallpaper todos os dias'),
              subtitle: const Text(
                'Aplica sozinho a foto do dia (Bing ou NASA APOD) '
                'quando o app abre ou em segundo plano.',
              ),
              value: _dailyEnabled,
              onChanged: (v) async {
                await DailyStore.setEnabled(v);
                setState(() => _dailyEnabled = v);
              },
            ),
          ),
          const SizedBox(height: 12),
          const Text(
            'Fonte do dia',
            style: TextStyle(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 8),
          SizedBox(
            width: double.infinity,
            child: SegmentedButton<DailySource>(
              segments: const [
                ButtonSegment(
                  value: DailySource.bing,
                  label: Text('Bing do dia'),
                ),
                ButtonSegment(
                  value: DailySource.nasa,
                  label: Text('NASA APOD'),
                ),
                ButtonSegment(
                  value: DailySource.alternate,
                  label: Text('Alternar'),
                ),
              ],
              selected: {_dailySource},
              showSelectedIcon: false,
              onSelectionChanged: (sel) async {
                await DailyStore.setSource(sel.first);
                setState(() => _dailySource = sel.first);
              },
            ),
          ),
          const SizedBox(height: 4),
          const Text(
            'Alternar: dia par usa o Bing, dia ímpar usa a NASA.',
            style: TextStyle(color: VistaraMuralisTheme.textSecondary),
          ),
          const SizedBox(height: 12),
          const Text(
            'Aplicar em',
            style: TextStyle(fontWeight: FontWeight.w600),
          ),
          const SizedBox(height: 8),
          SizedBox(
            width: double.infinity,
            child: SegmentedButton<DailyTarget>(
              segments: const [
                ButtonSegment(
                  value: DailyTarget.home,
                  label: Text('Tela inicial'),
                ),
                ButtonSegment(
                  value: DailyTarget.lock,
                  label: Text('Bloqueio'),
                ),
                ButtonSegment(
                  value: DailyTarget.both,
                  label: Text('Ambas'),
                ),
              ],
              selected: {_dailyTarget},
              showSelectedIcon: false,
              onSelectionChanged: (sel) async {
                await DailyStore.setTarget(sel.first);
                setState(() => _dailyTarget = sel.first);
              },
            ),
          ),
          const SizedBox(height: 12),
          _apiKeyCard(
            icon: Icons.rocket_launch,
            title: 'NASA APOD',
            subtitle: 'API key (DEMO_KEY por padrão)',
            controller: _nasaController,
            hint: 'DEMO_KEY ou sua chave da NASA',
            obscure: _nasaObscure,
            onToggleObscure: () =>
                setState(() => _nasaObscure = !_nasaObscure),
            onSave: () async {
              await DailyStore.setNasaApiKey(_nasaController.text);
              _snack('Chave da NASA salva.');
            },
            createUrl: 'https://api.nasa.gov',
          ),
          const SizedBox(height: 8),
          const Text(
            'Sem chave própria, o app usa a DEMO_KEY (gratuita, limitada '
            'a 30 requisições por hora). Crie a sua em api.nasa.gov — '
            'é grátis e sem cartão.',
            style: TextStyle(color: VistaraMuralisTheme.textSecondary),
          ),
          const SizedBox(height: 12),
          SizedBox(
            width: double.infinity,
            child: FilledButton.icon(
              onPressed: _dailyBusy ? null : _applyTodayNow,
              icon: _dailyBusy
                  ? const SizedBox(
                      width: 18,
                      height: 18,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Icon(Icons.today),
              label: const Text('Aplicar o de hoje agora'),
            ),
          ),
          const SizedBox(height: 12),
          Card(
            child: ListTile(
              leading: const Icon(Icons.history),
              title: const Text('Última troca automática'),
              subtitle: Text(_dailyStatusText),
            ),
          ),
          const SizedBox(height: 8),
          const Text(
            'A troca em segundo plano roda a cada 24h e pode atrasar '
            'por otimização de bateria. A verificação ao abrir o app '
            'sempre funciona. No Android 12+, tire o Vistara Muralis da '
            'otimização de bateria (Configurações do sistema → Apps → '
            'Vistara Muralis → Bateria → Sem restrições) para a troca ser pontual.',
            style: TextStyle(color: VistaraMuralisTheme.textSecondary),
          ),
          const _SectionTitle('Fontes opcionais'),
          const Text(
            'Wallhaven, Reddit e Openverse funcionam sem chave. '
            'Unsplash e Pexels só aparecem com chave válida — '
            'nenhuma chave é embutida no app.',
            style: TextStyle(color: VistaraMuralisTheme.textSecondary),
          ),
          const SizedBox(height: 12),
          _apiKeyCard(
            icon: Icons.image,
            title: 'Unsplash',
            subtitle: 'Access Key',
            controller: _unsplashController,
            hint: 'Cole sua Access Key do Unsplash',
            obscure: _unsplashObscure,
            onToggleObscure: () =>
                setState(() => _unsplashObscure = !_unsplashObscure),
            onSave: () async {
              await SettingsStore.setUnsplashKey(_unsplashController.text);
              _snack('Chave do Unsplash salva.');
            },
            createUrl: 'https://unsplash.com/developers',
          ),
          const SizedBox(height: 12),
          _apiKeyCard(
            icon: Icons.photo_library,
            title: 'Pexels',
            subtitle: 'API key',
            controller: _pexelsController,
            hint: 'Cole sua API key do Pexels',
            obscure: _pexelsObscure,
            onToggleObscure: () =>
                setState(() => _pexelsObscure = !_pexelsObscure),
            onSave: () async {
              await SettingsStore.setPexelsKey(_pexelsController.text);
              _snack('Chave do Pexels salva.');
            },
            createUrl: 'https://www.pexels.com/api/',
          ),
          const _SectionTitle('Downloads'),
          Card(
            child: ListTile(
              leading: const Icon(Icons.folder_outlined),
              title: const Text('Pasta de download'),
              subtitle: const Text('Downloads/Vistara Muralis/'),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => _snack('Os downloads ficam em Downloads/Vistara Muralis/.'),
            ),
          ),
          const _SectionTitle('Sobre'),
          Card(
            child: Column(
              children: [
                ListTile(
                  leading: const Icon(Icons.public),
                  title: const Text('wallhaven.cc'),
                  trailing: const Icon(Icons.open_in_new, size: 20),
                  onTap: () => _openUrl('https://wallhaven.cc'),
                ),
                const Divider(),
                ListTile(
                  leading: const Icon(Icons.forum),
                  title: const Text('reddit.com'),
                  trailing: const Icon(Icons.open_in_new, size: 20),
                  onTap: () => _openUrl('https://www.reddit.com'),
                ),
                const Divider(),
                ListTile(
                  leading: const Icon(Icons.public),
                  title: const Text('openverse.org'),
                  trailing: const Icon(Icons.open_in_new, size: 20),
                  onTap: () => _openUrl('https://openverse.org'),
                ),
                const Divider(),
                ListTile(
                  leading: const Icon(Icons.image),
                  title: const Text('bing.com (imagem do dia)'),
                  trailing: const Icon(Icons.open_in_new, size: 20),
                  onTap: () => _openUrl('https://www.bing.com'),
                ),
                const Divider(),
                ListTile(
                  leading: const Icon(Icons.rocket_launch),
                  title: const Text('api.nasa.gov (APOD)'),
                  trailing: const Icon(Icons.open_in_new, size: 20),
                  onTap: () => _openUrl('https://api.nasa.gov'),
                ),
              ],
            ),
          ),
          const SizedBox(height: 24),
          const Divider(),
          const SizedBox(height: 16),
          const Center(
            child: Text(
              'Vistara Muralis 1.0.0',
              style: TextStyle(fontWeight: FontWeight.bold),
            ),
          ),
          const SizedBox(height: 4),
          const Center(
            child: Text(
              'Wallpapers de Wallhaven, Reddit, Openverse,\nUnsplash, Pexels, Bing e NASA — tema dark OLED.',
              textAlign: TextAlign.center,
              style: TextStyle(color: VistaraMuralisTheme.textSecondary),
            ),
          ),
        ],
      ),
    );
  }

  Widget _apiKeyCard({
    required IconData icon,
    required String title,
    required String subtitle,
    required TextEditingController controller,
    required String hint,
    required bool obscure,
    required VoidCallback onToggleObscure,
    required Future<void> Function() onSave,
    required String createUrl,
  }) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Container(
                  width: 40,
                  height: 40,
                  decoration: BoxDecoration(
                    color: VistaraMuralisTheme.accent.withOpacity(0.15),
                    borderRadius: BorderRadius.circular(12),
                  ),
                  child: Icon(icon, color: VistaraMuralisTheme.accentSoft),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        title,
                        style: const TextStyle(
                          fontSize: 16,
                          fontWeight: FontWeight.bold,
                        ),
                      ),
                      Text(
                        subtitle,
                        style: const TextStyle(
                          color: VistaraMuralisTheme.textSecondary,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            TextField(
              controller: controller,
              obscureText: obscure,
              decoration: InputDecoration(
                hintText: hint,
                suffixIcon: IconButton(
                  icon: Icon(
                    obscure ? Icons.visibility : Icons.visibility_off,
                  ),
                  tooltip: obscure ? 'Mostrar chave' : 'Ocultar chave',
                  onPressed: onToggleObscure,
                ),
              ),
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  child: FilledButton.tonal(
                    onPressed: onSave,
                    child: Text('Salvar $title'),
                  ),
                ),
                const SizedBox(width: 8),
                TextButton(
                  onPressed: () => _openUrl(createUrl),
                  child: const Text('Criar chave'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Título de seção em caixa alta com acento violeta.
class _SectionTitle extends StatelessWidget {
  final String title;
  const _SectionTitle(this.title);

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, 24, 4, 12),
      child: Text(
        title.toUpperCase(),
        style: const TextStyle(
          fontSize: 12,
          fontWeight: FontWeight.w700,
          color: VistaraMuralisTheme.accentSoft,
          letterSpacing: 1.2,
        ),
      ),
    );
  }
}
