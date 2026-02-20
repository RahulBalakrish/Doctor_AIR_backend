import 'package:flutter/material.dart';
import 'package:font_awesome_flutter/font_awesome_flutter.dart';
import 'package:google_fonts/google_fonts.dart';

import 'auth_widgets.dart';

class SignInPage extends StatefulWidget {
  const SignInPage({super.key});

  @override
  State<SignInPage> createState() => _SignInPageState();
}

class _SignInPageState extends State<SignInPage>
    with SingleTickerProviderStateMixin {
  final GlobalKey<ScaffoldState> _scaffoldKey = GlobalKey<ScaffoldState>();

  late final TabController _tabBarController;

  late final TextEditingController _emailAddressCreateTextController;
  late final FocusNode _emailAddressCreateFocusNode;
  late final TextEditingController _passwordCreateTextController;
  late final FocusNode _passwordCreateFocusNode;
  late final TextEditingController _passwordCreateConfirmTextController;
  late final FocusNode _passwordCreateConfirmFocusNode;

  late final TextEditingController _emailAddressTextController;
  late final FocusNode _emailAddressFocusNode;
  late final TextEditingController _passwordTextController;
  late final FocusNode _passwordFocusNode;

  bool _passwordCreateVisibility = false;
  bool _passwordCreateConfirmVisibility = false;
  bool _passwordVisibility = false;

  @override
  void initState() {
    super.initState();
    _tabBarController = TabController(length: 2, vsync: this);

    _emailAddressCreateTextController = TextEditingController();
    _emailAddressCreateFocusNode = FocusNode();
    _passwordCreateTextController = TextEditingController();
    _passwordCreateFocusNode = FocusNode();
    _passwordCreateConfirmTextController = TextEditingController();
    _passwordCreateConfirmFocusNode = FocusNode();

    _emailAddressTextController = TextEditingController();
    _emailAddressFocusNode = FocusNode();
    _passwordTextController = TextEditingController();
    _passwordFocusNode = FocusNode();
  }

  @override
  void dispose() {
    _tabBarController.dispose();

    _emailAddressCreateTextController.dispose();
    _emailAddressCreateFocusNode.dispose();
    _passwordCreateTextController.dispose();
    _passwordCreateFocusNode.dispose();
    _passwordCreateConfirmTextController.dispose();
    _passwordCreateConfirmFocusNode.dispose();

    _emailAddressTextController.dispose();
    _emailAddressFocusNode.dispose();
    _passwordTextController.dispose();
    _passwordFocusNode.dispose();

    super.dispose();
  }

  String? _noopValidator(String? value) => null;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: () {
        FocusScope.of(context).unfocus();
        FocusManager.instance.primaryFocus?.unfocus();
      },
      child: Scaffold(
        key: _scaffoldKey,
        backgroundColor: Colors.white,
        body: SafeArea(
          top: true,
          child: Column(
            mainAxisSize: MainAxisSize.max,
            children: [
              AuthHeaderImage(
                imageUrl: 'https://picsum.photos/seed/649/600',
                width: 235.7,
                height: 124.9,
                borderRadius: 8,
              ),
              Expanded(
                child: Align(
                  alignment: AlignmentDirectional(0, 0),
                  child: Padding(
                    padding: EdgeInsetsDirectional.fromSTEB(0, 12, 0, 12),
                    child: Container(
                      width: double.infinity,
                      height: MediaQuery.sizeOf(context).height * 0.8,
                      constraints: BoxConstraints(
                        maxWidth: 530,
                      ),
                      decoration: BoxDecoration(
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: Padding(
                        padding: EdgeInsetsDirectional.fromSTEB(0, 16, 0, 0),
                        child: Column(
                          children: [
                            Expanded(
                              child: TabBarView(
                                controller: _tabBarController,
                                children: [
                                  CreateAccountTabContent(
                                    emailController:
                                        _emailAddressCreateTextController,
                                    emailFocusNode: _emailAddressCreateFocusNode,
                                    passwordController:
                                        _passwordCreateTextController,
                                    passwordFocusNode: _passwordCreateFocusNode,
                                    confirmPasswordController:
                                        _passwordCreateConfirmTextController,
                                    confirmPasswordFocusNode:
                                        _passwordCreateConfirmFocusNode,
                                    passwordVisible: _passwordCreateVisibility,
                                    confirmPasswordVisible:
                                        _passwordCreateConfirmVisibility,
                                    onTogglePasswordVisibility: () {
                                      setState(() {
                                        _passwordCreateVisibility =
                                            !_passwordCreateVisibility;
                                      });
                                    },
                                    onToggleConfirmPasswordVisibility: () {
                                      setState(() {
                                        _passwordCreateConfirmVisibility =
                                            !_passwordCreateConfirmVisibility;
                                      });
                                    },
                                    onGetStarted: () {
                                      print('Button pressed ...');
                                    },
                                    onGoogleSignUp: () {
                                      print('Button pressed ...');
                                    },
                                    validator: _noopValidator,
                                  ).animateOnPageLoad(animationsMap[
                                      'columnOnPageLoadAnimation1']!),
                                  LoginTabContent(
                                    emailController: _emailAddressTextController,
                                    emailFocusNode: _emailAddressFocusNode,
                                    passwordController: _passwordTextController,
                                    passwordFocusNode: _passwordFocusNode,
                                    passwordVisible: _passwordVisibility,
                                    onTogglePasswordVisibility: () {
                                      setState(() {
                                        _passwordVisibility = !_passwordVisibility;
                                      });
                                    },
                                    onSignIn: () async {
                                      GoRouter.of(context).prepareAuthEvent();
                                      await authManager.signIn();
                                      context.goNamedAuth(
                                          SignInPageWidget.routeName,
                                          context.mounted);
                                    },
                                    onGoogleSignIn: () {
                                      print('Button pressed ...');
                                    },
                                    onForgotPassword: () {
                                      print('Button pressed ...');
                                    },
                                    validator: _noopValidator,
                                  ).animateOnPageLoad(animationsMap[
                                      'columnOnPageLoadAnimation2']!),
                                ],
                              ),
                            ),
                            Align(
                              alignment: Alignment(0, 0),
                              child: AuthTabBar(
                                controller: _tabBarController,
                                onTap: (i) async {
                                  [() async {}, () async {}][i]();
                                },
                              ),
                            ),
                          ],
                        ),
                      ),
                    ).animateOnPageLoad(
                        animationsMap['containerOnPageLoadAnimation']!),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
