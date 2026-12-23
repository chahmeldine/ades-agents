import 'package:flutter/material.dart';

import 'app_colors.dart';

/// Tokens typographiques générés depuis app-manifest/design-tokens.json.
/// NE PAS modifier manuellement — éditer les design tokens.
class AppTextStyles {
  AppTextStyles._();

  static const TextStyle titleLarge = TextStyle(
    fontFamily: 'Inter',
    fontSize: 20,
    fontWeight: FontWeight.w600,
    color: AppColors.textPrimary,
  );

  static const TextStyle bodyMedium = TextStyle(
    fontFamily: 'Inter',
    fontSize: 14,
    fontWeight: FontWeight.w400,
    color: AppColors.textPrimary,
  );

  static const TextStyle labelSmall = TextStyle(
    fontFamily: 'Inter',
    fontSize: 12,
    fontWeight: FontWeight.w500,
    color: AppColors.textSecondary,
  );

  static TextTheme get textTheme => const TextTheme(
        titleLarge: titleLarge,
        bodyMedium: bodyMedium,
        labelSmall: labelSmall,
      );
}
