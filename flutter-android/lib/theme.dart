import 'package:flutter/material.dart';

/// Tema dark do Vistara Muralis — Material 3 completo.
/// Fundo #0B0B0F, superfícies/cards #16161C, borda #262626,
/// texto #F5F5F7, secundário #A1A1AA, acento violeta #7C5CFF,
/// acento secundário ciano #22D3EE, sucesso #22C55E.
/// Cantos arredondados 16–20 em botões, cards, chips e campos.
class VistaraMuralisTheme {
  static const Color accent = Color(0xFF7C5CFF);
  static const Color accentSoft = Color(0xFF9D7BFF);
  static const Color accentDeep = Color(0xFF5A2EE6);
  static const Color cyan = Color(0xFF22D3EE);
  static const Color background = Color(0xFF0B0B0F);
  static const Color surface = Color(0xFF16161C);
  static const Color card = Color(0xFF16161C);
  static const Color cardBorder = Color(0xFF262626);
  static const Color textPrimary = Color(0xFFF5F5F7);
  static const Color textSecondary = Color(0xFFA1A1AA);
  static const Color success = Color(0xFF22C55E);
  static const Color error = Color(0xFFEF4444);

  static const BorderRadius radius16 =
      BorderRadius.all(Radius.circular(16));
  static const BorderRadius radius20 =
      BorderRadius.all(Radius.circular(20));

  static ThemeData get dark => ThemeData(
        brightness: Brightness.dark,
        useMaterial3: true,
        scaffoldBackgroundColor: background,
        colorScheme: const ColorScheme.dark(
          primary: accent,
          onPrimary: Colors.white,
          secondary: cyan,
          onSecondary: Colors.black,
          surface: surface,
          onSurface: textPrimary,
          background: background,
          onBackground: textPrimary,
          error: error,
          onError: Colors.white,
        ),
        primaryColor: accent,
        appBarTheme: const AppBarTheme(
          backgroundColor: background,
          surfaceTintColor: Colors.transparent,
          foregroundColor: textPrimary,
          elevation: 0,
          scrolledUnderElevation: 0,
          centerTitle: false,
          titleTextStyle: TextStyle(
            color: textPrimary,
            fontSize: 20,
            fontWeight: FontWeight.bold,
          ),
        ),
        navigationBarTheme: NavigationBarThemeData(
          backgroundColor: background,
          elevation: 0,
          indicatorColor: accent.withOpacity(0.25),
          labelTextStyle: MaterialStateProperty.resolveWith((states) {
            final selected = states.contains(MaterialState.selected);
            return TextStyle(
              fontSize: 12,
              fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
              color: selected ? Colors.white : textSecondary,
            );
          }),
          iconTheme: MaterialStateProperty.resolveWith((states) {
            final selected = states.contains(MaterialState.selected);
            return IconThemeData(
              color: selected ? Colors.white : textSecondary,
              size: 24,
            );
          }),
        ),
        cardTheme: CardThemeData(
          color: card,
          elevation: 0,
          margin: EdgeInsets.zero,
          shape: RoundedRectangleBorder(
            borderRadius: radius20,
            side: const BorderSide(color: cardBorder),
          ),
        ),
        chipTheme: ChipThemeData(
          backgroundColor: surface,
          selectedColor: accent,
          checkmarkColor: Colors.white,
          labelStyle: const TextStyle(color: textPrimary),
          secondaryLabelStyle: const TextStyle(color: Colors.white),
          side: const BorderSide(color: cardBorder),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(20),
          ),
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        ),
        searchBarTheme: SearchBarThemeData(
          backgroundColor: MaterialStateProperty.all(surface),
          elevation: MaterialStateProperty.all(0),
          side: MaterialStateProperty.all(
            const BorderSide(color: cardBorder),
          ),
          shape: MaterialStateProperty.all(
            RoundedRectangleBorder(borderRadius: radius16),
          ),
          hintStyle: MaterialStateProperty.all(
            const TextStyle(color: textSecondary),
          ),
          textStyle: MaterialStateProperty.all(
            const TextStyle(color: textPrimary),
          ),
        ),
        inputDecorationTheme: InputDecorationTheme(
          filled: true,
          fillColor: surface,
          contentPadding:
              const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
          border: OutlineInputBorder(
            borderRadius: radius16,
            borderSide: const BorderSide(color: cardBorder),
          ),
          enabledBorder: OutlineInputBorder(
            borderRadius: radius16,
            borderSide: const BorderSide(color: cardBorder),
          ),
          focusedBorder: OutlineInputBorder(
            borderRadius: radius16,
            borderSide: const BorderSide(color: accent, width: 1.5),
          ),
          errorBorder: OutlineInputBorder(
            borderRadius: radius16,
            borderSide: const BorderSide(color: error),
          ),
          hintStyle: const TextStyle(color: textSecondary),
          labelStyle: const TextStyle(color: textSecondary),
          prefixIconColor: textSecondary,
          suffixIconColor: textSecondary,
        ),
        filledButtonTheme: FilledButtonThemeData(
          style: FilledButton.styleFrom(
            backgroundColor: accent,
            foregroundColor: Colors.white,
            shape: RoundedRectangleBorder(borderRadius: radius16),
            padding:
                const EdgeInsets.symmetric(vertical: 16, horizontal: 24),
            textStyle: const TextStyle(
              fontSize: 16,
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
        elevatedButtonTheme: ElevatedButtonThemeData(
          style: ElevatedButton.styleFrom(
            backgroundColor: accent,
            foregroundColor: Colors.white,
            shape: RoundedRectangleBorder(borderRadius: radius16),
            padding:
                const EdgeInsets.symmetric(vertical: 14, horizontal: 20),
          ),
        ),
        outlinedButtonTheme: OutlinedButtonThemeData(
          style: OutlinedButton.styleFrom(
            foregroundColor: textPrimary,
            side: const BorderSide(color: cardBorder),
            shape: RoundedRectangleBorder(borderRadius: radius16),
            padding:
                const EdgeInsets.symmetric(vertical: 14, horizontal: 20),
          ),
        ),
        textButtonTheme: TextButtonThemeData(
          style: TextButton.styleFrom(foregroundColor: accentSoft),
        ),
        snackBarTheme: const SnackBarThemeData(
          backgroundColor: surface,
          contentTextStyle: TextStyle(color: Colors.white),
          actionTextColor: accentSoft,
          behavior: SnackBarBehavior.floating,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.all(Radius.circular(12)),
          ),
        ),
        dialogTheme: DialogThemeData(
          backgroundColor: surface,
          shape: RoundedRectangleBorder(borderRadius: radius20),
          titleTextStyle: const TextStyle(
            color: textPrimary,
            fontSize: 18,
            fontWeight: FontWeight.bold,
          ),
        ),
        bottomSheetTheme: const BottomSheetThemeData(
          backgroundColor: surface,
          dragHandleColor: Color(0xFF3F3F46),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.vertical(top: Radius.circular(24)),
          ),
        ),
        segmentedButtonTheme: SegmentedButtonThemeData(
          style: SegmentedButton.styleFrom(
            selectedBackgroundColor: accent,
            selectedForegroundColor: Colors.white,
            backgroundColor: surface,
            foregroundColor: textSecondary,
            side: const BorderSide(color: cardBorder),
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(12),
            ),
          ),
        ),
        dividerTheme: const DividerThemeData(
          color: cardBorder,
          thickness: 1,
          space: 1,
        ),
        progressIndicatorTheme:
            const ProgressIndicatorThemeData(color: accent),
        listTileTheme: const ListTileThemeData(
          textColor: textPrimary,
          iconColor: textSecondary,
          titleTextStyle: TextStyle(color: textPrimary),
          subtitleTextStyle: TextStyle(color: textSecondary),
        ),
        textTheme: const TextTheme(
          bodyLarge: TextStyle(color: textPrimary),
          bodyMedium: TextStyle(color: textPrimary),
          bodySmall: TextStyle(color: textSecondary),
          titleLarge: TextStyle(
            color: textPrimary,
            fontWeight: FontWeight.bold,
          ),
          titleMedium: TextStyle(
            color: textPrimary,
            fontWeight: FontWeight.bold,
          ),
          labelLarge: TextStyle(color: textPrimary),
        ),
      );
}
