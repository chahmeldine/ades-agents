import 'package:envied/envied.dart';

part 'env.g.dart';

/// Variables d'environnement injectées au build.
/// Valeurs lues depuis .env (jamais commitées).
/// Généré par : dart run build_runner build
@Envied(path: '.env', obfuscate: true)
abstract class Env {
  @EnviedField(varName: 'SUPABASE_URL')
  static final String supabaseUrl = _Env.supabaseUrl;

  @EnviedField(varName: 'SUPABASE_ANON_KEY')
  static final String supabaseAnonKey = _Env.supabaseAnonKey;

  @EnviedField(varName: 'API_BASE_URL', defaultValue: '')
  static final String apiBaseUrl = _Env.apiBaseUrl;
}
