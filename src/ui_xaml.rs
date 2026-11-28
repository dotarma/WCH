//! Fluent Windows 11 WinUI 3 (Windows App SDK 1.8+) XAML layout for WCH.
//!
//! Follows `winui3-full-skill` production standards:
//! - Semantic `ThemeDictionaries` (Light & Dark) + standard `{ThemeResource}` tokens (zero hardcoded dark chrome)
//! - Native GPU Composition Implicit Transitions (`Vector3Transition`, `ScalarTransition`, `BrushTransition`)
//! - Staggered `EntranceThemeTransition` + `RepositionThemeTransition` on every page
//! - `ThemeShadow` elevation depth on floating notifications
//! - Full `AutomationProperties.Name` accessibility & informative `ToolTipService.ToolTip` Win32 hints

pub const MAIN_XAML: &str = r##"
<Grid xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
      xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
      x:Name="RootGrid"
      Background="Transparent">

    <Grid.Resources>
        <ResourceDictionary>
            <ResourceDictionary.ThemeDictionaries>
                <ResourceDictionary x:Key="Dark">
                    <SolidColorBrush x:Key="WchBadgeBgBrush" Color="#18FFFFFF"/>
                    <SolidColorBrush x:Key="WchBadgeBorderBrush" Color="#28FFFFFF"/>
                    <SolidColorBrush x:Key="WchNavActiveBrush" Color="#18FFFFFF"/>
                    <SolidColorBrush x:Key="WchSubtleBoxBrush" Color="#14FFFFFF"/>
                    <SolidColorBrush x:Key="WchPreviewFrameBg" Color="#12151E"/>
                    <SolidColorBrush x:Key="WchPreviewFrameStroke" Color="#28FFFFFF"/>
                    <SolidColorBrush x:Key="WchToastBgBrush" Color="#EE151B28"/>
                    <SolidColorBrush x:Key="WchToastFgBrush" Color="#F0F6FC"/>
                </ResourceDictionary>
                <ResourceDictionary x:Key="Light">
                    <SolidColorBrush x:Key="WchBadgeBgBrush" Color="#0F000000"/>
                    <SolidColorBrush x:Key="WchBadgeBorderBrush" Color="#1E000000"/>
                    <SolidColorBrush x:Key="WchNavActiveBrush" Color="#12000000"/>
                    <SolidColorBrush x:Key="WchSubtleBoxBrush" Color="#0A000000"/>
                    <SolidColorBrush x:Key="WchPreviewFrameBg" Color="#EEF1F6"/>
                    <SolidColorBrush x:Key="WchPreviewFrameStroke" Color="#22000000"/>
                    <SolidColorBrush x:Key="WchToastBgBrush" Color="#F4FFFFFF"/>
                    <SolidColorBrush x:Key="WchToastFgBrush" Color="#111827"/>
                </ResourceDictionary>
            </ResourceDictionary.ThemeDictionaries>
        </ResourceDictionary>
    </Grid.Resources>

    <Grid.BackgroundTransition>
        <BrushTransition Duration="0:0:0.25"/>
    </Grid.BackgroundTransition>

    <Grid.RowDefinitions>
        <RowDefinition Height="48"/>
        <RowDefinition Height="*"/>
    </Grid.RowDefinitions>

    <!-- Custom Windows 11 Title Bar + Live Theme & Backdrop Quick Switchers -->
    <Grid Grid.Row="0" Background="Transparent">
        <Grid.ColumnDefinitions>
            <ColumnDefinition Width="*"/>
            <ColumnDefinition Width="Auto"/>
            <ColumnDefinition Width="138"/>
        </Grid.ColumnDefinitions>

        <!-- Drag Region -->
        <Grid x:Name="AppTitleBar" Grid.Column="0" Background="Transparent" Padding="16,0,12,0">
            <StackPanel Orientation="Horizontal" Spacing="10" VerticalAlignment="Center">
                <Image x:Name="TitleBarIcon" Width="20" Height="20" Stretch="Uniform" AutomationProperties.Name="WCH App Icon"/>
                <TextBlock Text="WCH" FontSize="13" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}" VerticalAlignment="Center"/>
                <TextBlock Text="Windows Cursor Helper" FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" VerticalAlignment="Center"/>
                <Border Background="{ThemeResource WchBadgeBgBrush}"
                        BorderBrush="{ThemeResource WchBadgeBorderBrush}"
                        BorderThickness="1"
                        CornerRadius="10"
                        Padding="8,2"
                        VerticalAlignment="Center"
                        Margin="6,0,0,0">
                    <TextBlock x:Name="TitleSchemePill" Text="Loading..." FontSize="11" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" FontWeight="SemiBold"/>
                </Border>
            </StackPanel>
        </Grid>

        <!-- Interactive TitleBar Quick Controls (Outside Drag Region!) -->
        <StackPanel Grid.Column="1" Orientation="Horizontal" Spacing="6" VerticalAlignment="Center" Margin="0,0,10,0">
            <Button x:Name="BtnCycleBackdrop"
                    TabIndex="20"
                    Padding="9,4"
                    CornerRadius="6"
                    FontSize="11.5"
                    Background="Transparent"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    AutomationProperties.Name="Switch Window Backdrop Material"
                    ToolTipService.ToolTip="Switch Windows 11 SystemBackdrop: Mica Base / Mica Alt / Desktop Acrylic">
                <StackPanel Orientation="Horizontal" Spacing="6">
                    <FontIcon Glyph="&#xE81E;" FontSize="12"/>
                    <TextBlock x:Name="TxtBackdropMode" Text="Mica" FontSize="11.5"/>
                </StackPanel>
            </Button>
            <Button x:Name="BtnCycleTheme"
                    TabIndex="21"
                    Padding="9,4"
                    CornerRadius="6"
                    FontSize="11.5"
                    Background="Transparent"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    AutomationProperties.Name="Switch Application Theme"
                    ToolTipService.ToolTip="Switch App Theme: System / Dark / Light (live RequestedTheme + TitleBar sync)">
                <StackPanel Orientation="Horizontal" Spacing="6">
                    <TextBlock x:Name="IconThemeMode" FontFamily="Segoe Fluent Icons, Segoe MDL2 Assets" Text="&#xE793;" FontSize="12" VerticalAlignment="Center"/>
                    <TextBlock x:Name="TxtThemeMode" Text="System" FontSize="11.5" VerticalAlignment="Center"/>
                </StackPanel>
            </Button>
        </StackPanel>
    </Grid>

    <!-- Main Body: Animated Left Navigation Rail + Content Stage -->
    <Grid Grid.Row="1">
        <Grid.ColumnDefinitions>
            <ColumnDefinition Width="232"/>
            <ColumnDefinition Width="*"/>
        </Grid.ColumnDefinitions>

        <!-- Sidebar Navigation Pane -->
        <Grid Grid.Column="0" Padding="12,8,10,16">
            <Grid.RowDefinitions>
                <RowDefinition Height="Auto"/>
                <RowDefinition Height="*"/>
                <RowDefinition Height="Auto"/>
            </Grid.RowDefinitions>

            <!-- Navigation Buttons + Sliding GPU-Animated Accent Pill -->
            <Grid Grid.Row="0">
                <Border x:Name="NavPill"
                        Width="4" Height="22"
                        CornerRadius="2"
                        Background="{ThemeResource AccentFillColorDefaultBrush}"
                        HorizontalAlignment="Left"
                        VerticalAlignment="Top"
                        Margin="4,11,0,0">
                    <Border.TranslationTransition>
                        <Vector3Transition Duration="0:0:0.28"/>
                    </Border.TranslationTransition>
                </Border>

                <StackPanel Spacing="6">
                    <Grid x:Name="NavBg0" CornerRadius="8" Background="{ThemeResource WchNavActiveBrush}">
                        <Grid.BackgroundTransition>
                            <BrushTransition Duration="0:0:0.18"/>
                        </Grid.BackgroundTransition>
                        <Button x:Name="NavBtn0" TabIndex="1" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0" AutomationProperties.Name="Pointer and Precision Tweaks">
                            <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                                <FontIcon Glyph="&#xE8B0;" FontSize="15"/>
                                <TextBlock Text="Pointer &amp; Precision" FontSize="13.5" FontWeight="SemiBold"/>
                            </StackPanel>
                        </Button>
                    </Grid>
                    <Grid x:Name="NavBg1" CornerRadius="8" Background="Transparent">
                        <Grid.BackgroundTransition>
                            <BrushTransition Duration="0:0:0.18"/>
                        </Grid.BackgroundTransition>
                        <Button x:Name="NavBtn1" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0" AutomationProperties.Name="Effects and X-Mouse Settings">
                            <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                                <FontIcon Glyph="&#xE790;" FontSize="15"/>
                                <TextBlock Text="Effects &amp; X-Mouse" FontSize="13.5"/>
                            </StackPanel>
                        </Button>
                    </Grid>
                    <Grid x:Name="NavBg2" CornerRadius="8" Background="Transparent">
                        <Grid.BackgroundTransition>
                            <BrushTransition Duration="0:0:0.18"/>
                        </Grid.BackgroundTransition>
                        <Button x:Name="NavBtn2" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0" AutomationProperties.Name="Cursor Schemes and 17 Slots Manager">
                            <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                                <FontIcon Glyph="&#xE8B7;" FontSize="15"/>
                                <TextBlock Text="Schemes &amp; 17 Slots" FontSize="13.5"/>
                            </StackPanel>
                        </Button>
                    </Grid>
                    <Grid x:Name="NavBg3" CornerRadius="8" Background="Transparent">
                        <Grid.BackgroundTransition>
                            <BrushTransition Duration="0:0:0.18"/>
                        </Grid.BackgroundTransition>
                        <Button x:Name="NavBtn3" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0" AutomationProperties.Name="Cursor Binary Inspector and ANI FPS Lab">
                            <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                                <FontIcon Glyph="&#xE943;" FontSize="15"/>
                                <TextBlock Text=".cur / .ani FPS Lab" FontSize="13.5"/>
                            </StackPanel>
                        </Button>
                    </Grid>
                    <Grid x:Name="NavBg4" CornerRadius="8" Background="Transparent">
                        <Grid.BackgroundTransition>
                            <BrushTransition Duration="0:0:0.18"/>
                        </Grid.BackgroundTransition>
                        <Button x:Name="NavBtn4" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0" AutomationProperties.Name="CHRD High Refresh Rate DWM VSync Cursor Daemon">
                            <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                                <FontIcon Glyph="&#xE945;" FontSize="15"/>
                                <TextBlock Text="CHRD 144Hz+ VSync" FontSize="13.5"/>
                            </StackPanel>
                        </Button>
                    </Grid>
                </StackPanel>
            </Grid>

            <!-- Live Animated Active Cursor Telemetry Card (with Hover ScaleTransition!) -->
            <Border x:Name="LiveCard"
                    Grid.Row="2"
                    Background="{ThemeResource CardBackgroundFillColorDefaultBrush}"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    CornerRadius="12"
                    Padding="12">
                <Border.ScaleTransition>
                    <Vector3Transition Duration="0:0:0.18"/>
                </Border.ScaleTransition>
                <StackPanel Spacing="10">
                    <Grid>
                        <TextBlock Text="LIVE POINTER" FontSize="10.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorSecondaryBrush}" VerticalAlignment="Center"/>
                        <Border x:Name="LiveDot" Width="8" Height="8" CornerRadius="4" Background="{ThemeResource AccentFillColorDefaultBrush}" HorizontalAlignment="Right" VerticalAlignment="Center">
                            <Border.OpacityTransition>
                                <ScalarTransition Duration="0:0:0.45"/>
                            </Border.OpacityTransition>
                        </Border>
                    </Grid>
                    <Border CornerRadius="8" BorderThickness="1" BorderBrush="{ThemeResource WchPreviewFrameStroke}" HorizontalAlignment="Center" Width="176" Height="84" Background="{ThemeResource WchPreviewFrameBg}">
                        <Grid>
                            <Grid.ColumnDefinitions>
                                <ColumnDefinition Width="*"/>
                                <ColumnDefinition Width="*"/>
                            </Grid.ColumnDefinitions>
                            <Image x:Name="LiveArrowPreview" Grid.Column="0" Width="76" Height="76" Stretch="Uniform" AutomationProperties.Name="Live Normal Cursor Preview"/>
                            <Image x:Name="LiveBusyPreview" Grid.Column="1" Width="76" Height="76" Stretch="Uniform" AutomationProperties.Name="Live Busy Animated Cursor Preview"/>
                        </Grid>
                    </Border>
                    <TextBlock x:Name="LiveStatsText" Text="32px · 10/20 (1.00x) · Hover 400ms" FontSize="11.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}" HorizontalAlignment="Center" TextWrapping="Wrap" TextAlignment="Center"/>
                    <Grid ColumnSpacing="6">
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width="*"/>
                            <ColumnDefinition Width="*"/>
                        </Grid.ColumnDefinitions>
                        <Button x:Name="BtnRefreshSys" Grid.Column="0" HorizontalAlignment="Stretch" FontSize="11.5" Padding="6,5" CornerRadius="6" AutomationProperties.Name="Reload Windows Cursor State" ToolTipService.ToolTip="Reload SPI_SETCURSORS and re-read Registry values">
                            <StackPanel Orientation="Horizontal" Spacing="5" HorizontalAlignment="Center">
                                <FontIcon x:Name="IconReload" Glyph="&#xE72C;" FontSize="11.5">
                                    <FontIcon.RotationTransition>
                                        <ScalarTransition Duration="0:0:0.42"/>
                                    </FontIcon.RotationTransition>
                                </FontIcon>
                                <TextBlock Text="Reload" FontSize="11.5"/>
                            </StackPanel>
                        </Button>
                        <Button x:Name="BtnResetAll" Grid.Column="1" Content="Reset All" HorizontalAlignment="Stretch" FontSize="11.5" Padding="6,5" CornerRadius="6" AutomationProperties.Name="Reset All Pointer Tweaks to Windows Defaults" ToolTipService.ToolTip="Restore all pointer, hover, double-click, trails, and X-Mouse tweaks to stock Windows defaults"/>
                    </Grid>
                </StackPanel>
            </Border>
        </Grid>

        <!-- Main Scrollable Content Host + ThemeShadow Receiver & Floating Toast -->
        <Grid Grid.Column="1" Margin="4,0,16,16">
            <Border x:Name="ContentLayer"
                    Background="{ThemeResource LayerFillColorDefaultBrush}"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    CornerRadius="12">
                <Border.BackgroundTransition>
                    <BrushTransition Duration="0:0:0.25"/>
                </Border.BackgroundTransition>
                <Grid x:Name="ContentRoot">
                    <!-- ==================== PAGE 0: POINTER & PRECISION ==================== -->
                    <ScrollViewer x:Name="Page0" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel.ChildrenTransitions>
                                <TransitionCollection>
                                    <EntranceThemeTransition IsStaggeringEnabled="True" FromVerticalOffset="24"/>
                                    <RepositionThemeTransition/>
                                </TransitionCollection>
                            </StackPanel.ChildrenTransitions>

                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Pointer &amp; Precision Tweaks" FontSize="24" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                <TextBlock Text="Granular pixel sizing, true 1:1 mouse gain, acceleration curves, hover &amp; double-click tolerances hidden from Windows Settings." FontSize="13" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                            </StackPanel>

                            <!-- Card: Exact Pixel Cursor Base Size (16..256 px) -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <Grid ColumnSpacing="12">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="Auto"/>
                                        </Grid.ColumnDefinitions>
                                        <StackPanel Grid.Column="0" Spacing="2">
                                            <TextBlock Text="Exact Cursor Base Size (16–256 px)" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                            <TextBlock Text="Windows Settings locks you to coarse 16px jumps starting at 32px. Set any exact pixel size down to 16px." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                                        </StackPanel>
                                        <Border Grid.Column="1" Background="{ThemeResource WchBadgeBgBrush}" CornerRadius="6" Padding="10,4" VerticalAlignment="Center">
                                            <TextBlock x:Name="ValCursorSize" Text="32 px" FontSize="13" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}"/>
                                        </Border>
                                    </Grid>
                                    <Slider x:Name="SliderCursorSize" Minimum="16" Maximum="256" StepFrequency="1" Value="32" AutomationProperties.Name="Exact Cursor Base Size in Pixels" ToolTipService.ToolTip="HKCU\Control Panel\Cursors\CursorBaseSize (16–256 px) + SPI_SETCURSORS"/>
                                    <StackPanel Orientation="Horizontal" Spacing="8">
                                        <Button x:Name="BtnSize24" Content="24 px (Mini)" Padding="10,4" CornerRadius="6" FontSize="12" AutomationProperties.Name="Set Cursor Size to 24 pixels"/>
                                        <Button x:Name="BtnSize32" Content="32 px (Default)" Padding="10,4" CornerRadius="6" FontSize="12" AutomationProperties.Name="Set Cursor Size to 32 pixels"/>
                                        <Button x:Name="BtnSize48" Content="48 px (1.5x)" Padding="10,4" CornerRadius="6" FontSize="12" AutomationProperties.Name="Set Cursor Size to 48 pixels"/>
                                        <Button x:Name="BtnSize64" Content="64 px (2x HD)" Padding="10,4" CornerRadius="6" FontSize="12" AutomationProperties.Name="Set Cursor Size to 64 pixels"/>
                                        <Button x:Name="BtnSize96" Content="96 px (3x)" Padding="10,4" CornerRadius="6" FontSize="12" AutomationProperties.Name="Set Cursor Size to 96 pixels"/>
                                    </StackPanel>
                                </StackPanel>
                            </Border>

                            <!-- Card: Sensitivity & Raw Acceleration Curve Visualizer -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <Grid ColumnSpacing="20">
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="260"/>
                                    </Grid.ColumnDefinitions>

                                    <StackPanel Grid.Column="0" Spacing="10">
                                        <Grid ColumnSpacing="12">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="*"/>
                                                <ColumnDefinition Width="Auto"/>
                                            </Grid.ColumnDefinitions>
                                            <StackPanel Grid.Column="0" Spacing="2">
                                                <TextBlock Text="Pointer Speed &amp; True 1:1 Gain" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                                <TextBlock Text="10/20 (classic 6/11) = exact 1.000x pixel-for-pixel movement." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                                            </StackPanel>
                                            <Border Grid.Column="1" Background="{ThemeResource WchBadgeBgBrush}" CornerRadius="6" Padding="10,4" VerticalAlignment="Center">
                                                <TextBlock x:Name="ValMouseSpeed" Text="10/20 · 1.000x" FontSize="13" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}"/>
                                            </Border>
                                        </Grid>
                                        <Slider x:Name="SliderMouseSpeed" Minimum="1" Maximum="20" StepFrequency="1" Value="10" AutomationProperties.Name="Pointer Speed Multiplier" ToolTipService.ToolTip="SPI_SETMOUSESPEED (1–20; notch 10 = exact 1.000x raw gain)"/>

                                        <Grid Margin="0,4,0,0">
                                            <CheckBox x:Name="ChkEnhancePrecision" Content="Enhance Pointer Precision (OS Acceleration)" AutomationProperties.Name="Toggle Enhance Pointer Precision" ToolTipService.ToolTip="SPI_SETMOUSE threshold1/threshold2/accel"/>
                                            <Button x:Name="BtnRaw1to1" Content="Set Raw 1:1 (No Accel)" HorizontalAlignment="Right" Padding="10,5" CornerRadius="6" FontSize="12" AutomationProperties.Name="Apply True 1 to 1 Raw Input Preset" ToolTipService.ToolTip="Sets 10/20 speed, disables OS acceleration, and writes linear 1:1 SmoothMouseX/YCurve"/>
                                        </Grid>

                                        <Grid ColumnSpacing="10" Margin="0,2,0,0">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="Auto"/>
                                                <ColumnDefinition Width="*"/>
                                            </Grid.ColumnDefinitions>
                                            <TextBlock Grid.Column="0" Text="SmoothMouse Curve:" VerticalAlignment="Center" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <ComboBox x:Name="ComboCurve" Grid.Column="1" HorizontalAlignment="Stretch" SelectedIndex="0" AutomationProperties.Name="SmoothMouse Acceleration Curve Preset" ToolTipService.ToolTip="Writes 40-byte 16.16 fixed-point SmoothMouseXCurve &amp; SmoothMouseYCurve to HKCU\Control Panel\Mouse">
                                                <ComboBoxItem Content="Windows Default (Ballistic Accel)"/>
                                                <ComboBoxItem Content="MarkC-Style Linear 1:1 (Zero Accel Curve)"/>
                                                <ComboBoxItem Content="Precision Low-Sens (Micro-Aim)"/>
                                                <ComboBoxItem Content="Fast Flick (High Velocity Boost)"/>
                                            </ComboBox>
                                        </Grid>
                                    </StackPanel>

                                    <!-- Live Theme-Adaptive Animated Acceleration Curve Graph -->
                                    <Border Grid.Column="1" Background="{ThemeResource WchPreviewFrameBg}" BorderBrush="{ThemeResource WchPreviewFrameStroke}" BorderThickness="1" CornerRadius="10" Padding="8">
                                        <StackPanel Spacing="4">
                                            <TextBlock Text="SMOOTHMOUSE X → Y CURVE" FontSize="10" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorSecondaryBrush}" HorizontalAlignment="Center"/>
                                            <Image x:Name="CurveCanvasImg" Width="240" Height="138" Stretch="Uniform" AutomationProperties.Name="Live Mouse Acceleration Curve Visualizer"/>
                                        </StackPanel>
                                    </Border>
                                </Grid>
                            </Border>

                            <!-- Card: Hidden Hover Activation & Double-Click Box -->
                            <Grid ColumnSpacing="14">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width="*"/>
                                    <ColumnDefinition Width="*"/>
                                </Grid.ColumnDefinitions>

                                <Border Grid.Column="0" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <StackPanel Spacing="2">
                                            <TextBlock Text="Hover Activation (Hidden SPI)" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                            <TextBlock Text="Tooltip &amp; taskbar preview delay + box radius." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                        </StackPanel>
                                        <Grid>
                                            <TextBlock Text="Hover Delay" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValHoverTime" Text="400 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderHoverTime" Minimum="50" Maximum="1500" StepFrequency="10" Value="400" AutomationProperties.Name="Hover Activation Delay in Milliseconds" ToolTipService.ToolTip="SPI_SETMOUSEHOVERTIME (ms) — hidden from Windows Settings"/>
                                        <Grid>
                                            <TextBlock Text="Hover Box Size (W × H)" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValHoverBox" Text="4 × 4 px" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderHoverBox" Minimum="1" Maximum="32" StepFrequency="1" Value="4" AutomationProperties.Name="Hover Box Tolerance Width and Height" ToolTipService.ToolTip="SPI_SETMOUSEHOVERWIDTH &amp; SPI_SETMOUSEHOVERHEIGHT (px)"/>
                                    </StackPanel>
                                </Border>

                                <Border Grid.Column="1" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <StackPanel Spacing="2">
                                            <TextBlock Text="Double-Click Exact Timing &amp; Box" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                            <TextBlock Text="Exact millisecond window &amp; max drift distance." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                        </StackPanel>
                                        <Grid>
                                            <TextBlock Text="Interval" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValDblClickTime" Text="500 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderDblClickTime" Minimum="100" Maximum="900" StepFrequency="10" Value="500" AutomationProperties.Name="Double Click Interval in Milliseconds" ToolTipService.ToolTip="SetDoubleClickTime / SPI_SETDOUBLECLICKTIME (exact ms)"/>
                                        <Grid>
                                            <TextBlock Text="Tolerance Box (W × H)" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValDblClickBox" Text="4 × 4 px" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderDblClickBox" Minimum="1" Maximum="32" StepFrequency="1" Value="4" AutomationProperties.Name="Double Click Drift Box Tolerance" ToolTipService.ToolTip="SPI_SETDOUBLECLKWIDTH &amp; SPI_SETDOUBLECLKHEIGHT (px)"/>
                                    </StackPanel>
                                </Border>
                            </Grid>
                        </StackPanel>
                    </ScrollViewer>

                    <!-- ==================== PAGE 1: EFFECTS & X-MOUSE ==================== -->
                    <ScrollViewer x:Name="Page1" Visibility="Collapsed" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel.ChildrenTransitions>
                                <TransitionCollection>
                                    <EntranceThemeTransition IsStaggeringEnabled="True" FromVerticalOffset="24"/>
                                    <RepositionThemeTransition/>
                                </TransitionCollection>
                            </StackPanel.ChildrenTransitions>

                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Effects, Visibility &amp; X-Mouse" FontSize="24" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                <TextBlock Text="Unlock extended trails (up to 15), Linux-style Focus-Follows-Mouse, exact ClickLock timing, and hidden scroll/touch tweaks." FontSize="13" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                            </StackPanel>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="12">
                                    <TextBlock Text="Visual &amp; Pointer Ergonomics" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                    <Grid ColumnSpacing="16" RowSpacing="8">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="*"/>
                                        </Grid.ColumnDefinitions>
                                        <Grid.RowDefinitions>
                                            <RowDefinition Height="Auto"/>
                                            <RowDefinition Height="Auto"/>
                                            <RowDefinition Height="Auto"/>
                                        </Grid.RowDefinitions>
                                        <CheckBox x:Name="ChkShadow" Grid.Row="0" Grid.Column="0" Content="Pointer Drop Shadow" AutomationProperties.Name="Toggle Pointer Drop Shadow" ToolTipService.ToolTip="SPI_SETCURSORSHADOW"/>
                                        <CheckBox x:Name="ChkSonar" Grid.Row="0" Grid.Column="1" Content="Ctrl-Key Sonar Ping (Locate Pointer)" AutomationProperties.Name="Toggle Ctrl Key Sonar Ping" ToolTipService.ToolTip="SPI_SETMOUSESONAR"/>
                                        <CheckBox x:Name="ChkVanish" Grid.Row="1" Grid.Column="0" Content="Hide Pointer While Typing" AutomationProperties.Name="Toggle Hide Pointer While Typing" ToolTipService.ToolTip="SPI_SETMOUSEVANISH"/>
                                        <CheckBox x:Name="ChkSnapTo" Grid.Row="1" Grid.Column="1" Content="Snap To Default Dialog Button" AutomationProperties.Name="Toggle Snap To Default Dialog Button" ToolTipService.ToolTip="SPI_SETSNAPTODEFBUTTON"/>
                                        <CheckBox x:Name="ChkContactViz" Grid.Row="2" Grid.Column="0" Content="Touch Contact Visualization" AutomationProperties.Name="Toggle Touch Contact Visualization" ToolTipService.ToolTip="HKCU\Control Panel\Cursors\ContactVisualization"/>
                                        <CheckBox x:Name="ChkGestureViz" Grid.Row="2" Grid.Column="1" Content="Pen &amp; Touch Gesture Feedback" AutomationProperties.Name="Toggle Pen and Touch Gesture Visualization" ToolTipService.ToolTip="HKCU\Control Panel\Cursors\GestureVisualization"/>
                                    </Grid>

                                    <Grid Margin="0,4,0,0">
                                        <TextBlock Text="Extended Pointer Trails (0 = Off, 2–15 — Windows UI stops at 7!)" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                        <TextBlock x:Name="ValTrails" Text="Off (0)" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                    </Grid>
                                    <Slider x:Name="SliderTrails" Minimum="0" Maximum="15" StepFrequency="1" Value="0" AutomationProperties.Name="Extended Pointer Trails Count" ToolTipService.ToolTip="SPI_SETMOUSETRAILS (0 = Off, 2–15 trails)"/>
                                </StackPanel>
                            </Border>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <StackPanel Spacing="2">
                                        <TextBlock Text="X-Mouse Focus-Follows-Mouse (Hidden Win32 Feature)" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        <TextBlock Text="Automatically focus windows simply by hovering over them — loved by tiling WM &amp; multi-monitor power users." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                                    </StackPanel>
                                    <StackPanel Orientation="Horizontal" Spacing="24">
                                        <CheckBox x:Name="ChkXMouseTrack" Content="Enable Focus-Follows-Mouse" AutomationProperties.Name="Enable X-Mouse Focus Follows Mouse" ToolTipService.ToolTip="SPI_SETACTIVEWINDOWTRACKING"/>
                                        <CheckBox x:Name="ChkXMouseRaise" Content="Auto-Raise Focused Window to Front" AutomationProperties.Name="Enable X-Mouse Auto Raise Window" ToolTipService.ToolTip="SPI_SETACTIVEWNDTRKZORDER"/>
                                    </StackPanel>
                                    <Grid>
                                        <TextBlock Text="Focus Activation Delay" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                        <TextBlock x:Name="ValXMouseDelay" Text="0 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                    </Grid>
                                    <Slider x:Name="SliderXMouseDelay" Minimum="0" Maximum="1000" StepFrequency="25" Value="0" AutomationProperties.Name="X-Mouse Focus Activation Delay in Milliseconds" ToolTipService.ToolTip="SPI_SETACTIVEWNDTRKTIMEOUT (ms)"/>
                                </StackPanel>
                            </Border>

                            <Grid ColumnSpacing="14">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width="*"/>
                                    <ColumnDefinition Width="*"/>
                                </Grid.ColumnDefinitions>

                                <Border Grid.Column="0" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <TextBlock Text="ClickLock Exact Duration" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        <CheckBox x:Name="ChkClickLock" Content="Enable ClickLock (Drag without holding)" AutomationProperties.Name="Enable ClickLock" ToolTipService.ToolTip="SPI_SETMOUSECLICKLOCK"/>
                                        <Grid>
                                            <TextBlock Text="Hold Time" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValClickLockMs" Text="1200 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderClickLockMs" Minimum="200" Maximum="2500" StepFrequency="50" Value="1200" AutomationProperties.Name="ClickLock Hold Time in Milliseconds" ToolTipService.ToolTip="SPI_SETMOUSECLICKLOCKTIME (ms)"/>
                                    </StackPanel>
                                </Border>

                                <Border Grid.Column="1" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <TextBlock Text="Wheel Scroll Lines &amp; Horizontal Tilt" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        <Grid>
                                            <TextBlock Text="Vertical Lines per Notch" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValScrollLines" Text="3 lines" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderScrollLines" Minimum="1" Maximum="20" StepFrequency="1" Value="3" AutomationProperties.Name="Vertical Wheel Scroll Lines" ToolTipService.ToolTip="SPI_SETWHEELSCROLLLINES"/>
                                        <Grid>
                                            <TextBlock Text="Horizontal Tilt Chars (Hidden)" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <TextBlock x:Name="ValScrollChars" Text="3 chars" FontSize="12.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderScrollChars" Minimum="1" Maximum="20" StepFrequency="1" Value="3" AutomationProperties.Name="Horizontal Wheel Tilt Characters" ToolTipService.ToolTip="SPI_SETWHEELSCROLLCHARS — hidden from Windows Settings"/>
                                    </StackPanel>
                                </Border>
                            </Grid>
                        </StackPanel>
                    </ScrollViewer>

                    <!-- ==================== PAGE 2: SCHEMES & 17 SLOTS ==================== -->
                    <ScrollViewer x:Name="Page2" Visibility="Collapsed" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel.ChildrenTransitions>
                                <TransitionCollection>
                                    <EntranceThemeTransition IsStaggeringEnabled="True" FromVerticalOffset="24"/>
                                    <RepositionThemeTransition/>
                                </TransitionCollection>
                            </StackPanel.ChildrenTransitions>

                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Cursor Schemes &amp; 17-Slot Manager" FontSize="24" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                <TextBlock Text="Switch schemes instantly, one-click import any cursor pack folder (no Admin/UAC), or replace individual slots." FontSize="13" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                            </StackPanel>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <TextBlock Text="Installed Windows Cursor Schemes" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                    <Grid ColumnSpacing="10">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="Auto"/>
                                            <ColumnDefinition Width="Auto"/>
                                            <ColumnDefinition Width="Auto"/>
                                        </Grid.ColumnDefinitions>
                                        <ComboBox x:Name="ComboSchemes" Grid.Column="0" HorizontalAlignment="Stretch" AutomationProperties.Name="Installed Cursor Schemes List"/>
                                        <Button x:Name="BtnApplyScheme" Grid.Column="1" Content="Apply Scheme" Padding="14,6" CornerRadius="6" AutomationProperties.Name="Apply Selected Cursor Scheme"/>
                                        <Button x:Name="BtnImportFolder" Grid.Column="2" Content="Import Pack Folder..." Padding="14,6" CornerRadius="6" AutomationProperties.Name="Import Cursor Pack Folder" ToolTipService.ToolTip="Auto-matches .cur/.ani files into all 17 slots and installs to %LOCALAPPDATA%\Cursors without UAC"/>
                                        <Button x:Name="BtnRestoreDefaultScheme" Grid.Column="3" Content="Windows Default" Padding="12,6" CornerRadius="6" AutomationProperties.Name="Restore Windows Default Cursor Scheme"/>
                                    </Grid>
                                </StackPanel>
                            </Border>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="12">
                                    <Grid>
                                        <TextBlock Text="Active 17 Cursor Slots (Live Light | Dark Preview)" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        <TextBlock Text="Select a role to inspect or swap its .cur/.ani" FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" HorizontalAlignment="Right" VerticalAlignment="Center"/>
                                    </Grid>

                                    <Grid ColumnSpacing="16">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="220"/>
                                        </Grid.ColumnDefinitions>

                                        <StackPanel Grid.Column="0" Spacing="10">
                                            <ComboBox x:Name="ComboSlotRole" HorizontalAlignment="Stretch" AutomationProperties.Name="Cursor Slot Role Selector"/>
                                            <Border Background="{ThemeResource WchSubtleBoxBrush}" CornerRadius="6" Padding="10,8">
                                                <TextBlock x:Name="TxtSlotPath" Text="(System Default)" FontSize="12" FontFamily="Cascadia Mono, Consolas" TextWrapping="Wrap" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                            </Border>
                                            <StackPanel Orientation="Horizontal" Spacing="8">
                                                <Button x:Name="BtnReplaceSlot" Content="Browse .cur / .ani..." Padding="12,6" CornerRadius="6" AutomationProperties.Name="Browse Custom Cursor File for Selected Slot"/>
                                                <Button x:Name="BtnInspectSlotInLab" Content="Open in .ani Lab" Padding="12,6" CornerRadius="6" AutomationProperties.Name="Inspect Selected Slot File in ANI Lab"/>
                                                <Button x:Name="BtnClearSlot" Content="Reset Slot" Padding="12,6" CornerRadius="6" AutomationProperties.Name="Reset Selected Cursor Slot to Default"/>
                                            </StackPanel>
                                        </StackPanel>

                                        <Border Grid.Column="1" Background="{ThemeResource WchPreviewFrameBg}" BorderBrush="{ThemeResource WchPreviewFrameStroke}" BorderThickness="1" CornerRadius="10" Padding="10" HorizontalAlignment="Stretch">
                                            <StackPanel Spacing="6" HorizontalAlignment="Center">
                                                <Image x:Name="SlotPreviewImg" Width="116" Height="116" Stretch="Uniform" AutomationProperties.Name="Selected Slot Cursor Preview"/>
                                                <TextBlock x:Name="SlotPreviewLabel" Text="Normal Select" FontSize="12" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}" HorizontalAlignment="Center"/>
                                            </StackPanel>
                                        </Border>
                                    </Grid>
                                </StackPanel>
                            </Border>
                        </StackPanel>
                    </ScrollViewer>

                    <!-- ==================== PAGE 3: .CUR / .ANI FPS LAB ==================== -->
                    <ScrollViewer x:Name="Page3" Visibility="Collapsed" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel.ChildrenTransitions>
                                <TransitionCollection>
                                    <EntranceThemeTransition IsStaggeringEnabled="True" FromVerticalOffset="24"/>
                                    <RepositionThemeTransition/>
                                </TransitionCollection>
                            </StackPanel.ChildrenTransitions>

                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text=".cur / .ani Binary Inspector &amp; FPS Patcher" FontSize="24" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                <TextBlock Text="Decode embedded DPI bitmaps, hotspots, 1bpp XOR vs 32bpp RGBA formats, and patch any .ani file's JifRate up to 60 FPS." FontSize="13" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                            </StackPanel>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <Grid ColumnSpacing="18">
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="170"/>
                                        <ColumnDefinition Width="*"/>
                                    </Grid.ColumnDefinitions>

                                    <Border Grid.Column="0" Background="{ThemeResource WchPreviewFrameBg}" BorderBrush="{ThemeResource WchPreviewFrameStroke}" BorderThickness="1" CornerRadius="10" Padding="10" VerticalAlignment="Top">
                                        <StackPanel Spacing="8" HorizontalAlignment="Center">
                                            <Image x:Name="LabPreviewImg" Width="136" Height="136" Stretch="Uniform" AutomationProperties.Name="Lab Cursor Live Preview"/>
                                            <TextBlock x:Name="LabFormatBadge" Text="No file loaded" FontSize="11.5" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" FontWeight="SemiBold" HorizontalAlignment="Center"/>
                                        </StackPanel>
                                    </Border>

                                    <StackPanel Grid.Column="1" Spacing="10">
                                        <StackPanel Orientation="Horizontal" Spacing="8">
                                            <Button x:Name="BtnLabPickFile" Content="Open .cur / .ani File..." Padding="14,6" CornerRadius="6" AutomationProperties.Name="Open Cursor File to Inspect"/>
                                            <Button x:Name="BtnLabLoadActiveBusy" Content="Inspect Active Busy" Padding="12,6" CornerRadius="6" AutomationProperties.Name="Load Active Busy Cursor into Inspector"/>
                                            <Button x:Name="BtnLabLoadActiveWorking" Content="Inspect Active Working" Padding="12,6" CornerRadius="6" AutomationProperties.Name="Load Active Working Cursor into Inspector"/>
                                        </StackPanel>

                                        <Border Background="{ThemeResource WchSubtleBoxBrush}" CornerRadius="8" Padding="12,10">
                                            <TextBlock x:Name="TxtLabDetails"
                                                       Text="Pick any .cur or .ani file to inspect embedded DPI sizes, hotspots, format (1bpp Hardware XOR vs 32-bit RGBA PNG/DIB), frame count, and JifRate."
                                                       FontFamily="Cascadia Mono, Consolas"
                                                       FontSize="12"
                                                       TextWrapping="Wrap"
                                                       Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        </Border>

                                        <Border Background="{ThemeResource WchBadgeBgBrush}" BorderBrush="{ThemeResource WchBadgeBorderBrush}" BorderThickness="1" CornerRadius="8" Padding="12,10">
                                            <StackPanel Spacing="8">
                                                <Grid>
                                                    <TextBlock Text=".ani JifRate / FPS Speed Patcher" FontSize="13.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                                    <TextBlock x:Name="ValPatchJif" Text="JifRate = 1 (60.0 FPS — Native Max)" FontSize="12" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}" HorizontalAlignment="Right" VerticalAlignment="Center"/>
                                                </Grid>
                                                <Slider x:Name="SliderPatchJif" Minimum="1" Maximum="10" StepFrequency="1" Value="1" AutomationProperties.Name="Target ANI JifRate Speed" ToolTipService.ToolTip="1 jiffy = 1/60s (JifRate=1 -> 60 FPS native max, 2 -> 30 FPS, 3 -> 20 FPS)"/>
                                                <Button x:Name="BtnLabPatchSave" Content="Save Speed-Patched .ani Copy..." Padding="14,6" CornerRadius="6" AutomationProperties.Name="Save Speed Patched ANI Cursor Copy"/>
                                            </StackPanel>
                                        </Border>
                                    </StackPanel>
                                </Grid>
                            </Border>
                        </StackPanel>
                    </ScrollViewer>

                    <!-- ==================== PAGE 4: BUILT-IN CHRD (144Hz+ DWM VSYNC) ==================== -->
                    <ScrollViewer x:Name="Page4" Visibility="Collapsed" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel.ChildrenTransitions>
                                <TransitionCollection>
                                    <EntranceThemeTransition IsStaggeringEnabled="True" FromVerticalOffset="24"/>
                                    <RepositionThemeTransition/>
                                </TransitionCollection>
                            </StackPanel.ChildrenTransitions>

                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <StackPanel Orientation="Horizontal" Spacing="10">
                                    <TextBlock Text="CHRD — 144Hz+ DWM VSync Engine" FontSize="24" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                    <Border Background="{ThemeResource WchBadgeBgBrush}" BorderBrush="{ThemeResource WchBadgeBorderBrush}" BorderThickness="1" CornerRadius="10" Padding="9,3" VerticalAlignment="Center">
                                        <TextBlock x:Name="ChrdStatusBadge" Text="Idle · Ready" FontSize="11.5" FontWeight="SemiBold" Foreground="{ThemeResource AccentTextFillColorPrimaryBrush}"/>
                                    </Border>
                                </StackPanel>
                                <TextBlock Text="Built-in Cursor High-Refresh Daemon bypassing Windows' 60 FPS .ani limit via pre-baked 1bpp hardware XOR frames synced to DwmFlush()." FontSize="13" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                            </StackPanel>

                            <!-- Card 1: Engine Start / Stop + Live VSync Telemetry -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <Grid ColumnSpacing="14">
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="Auto"/>
                                        <ColumnDefinition Width="Auto"/>
                                    </Grid.ColumnDefinitions>

                                    <StackPanel Grid.Column="0" Spacing="3" VerticalAlignment="Center">
                                        <TextBlock x:Name="TxtChrdHeadline" Text="Measuring Monitor DWM VSync..." FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                        <TextBlock x:Name="TxtChrdSub" Text="Smart Daemon makes 0 cursor updates during normal pointer movement and auto-restores on Stop or app close." FontSize="12" Foreground="{ThemeResource TextFillColorSecondaryBrush}" TextWrapping="Wrap"/>
                                    </StackPanel>

                                    <Button x:Name="BtnChrdToggle"
                                            Grid.Column="1"
                                            Padding="16,8"
                                            CornerRadius="6"
                                            FontWeight="SemiBold"
                                            VerticalAlignment="Center"
                                            AutomationProperties.Name="Start or Stop CHRD High Refresh Cursor Daemon"
                                            ToolTipService.ToolTip="Starts or stops the DwmFlush() VSync hardware XOR cursor loop (always restores Windows cursors cleanly on stop)">
                                        <StackPanel Orientation="Horizontal" Spacing="7">
                                            <FontIcon Glyph="&#xE945;" FontSize="13"/>
                                            <TextBlock x:Name="TxtChrdToggle" Text="Start CHRD Engine" FontWeight="SemiBold"/>
                                        </StackPanel>
                                    </Button>

                                    <Button x:Name="BtnChrdSelfTest"
                                            Grid.Column="2"
                                            Content="Run Self-Test"
                                            Padding="14,8"
                                            CornerRadius="6"
                                            VerticalAlignment="Center"
                                            AutomationProperties.Name="Run Safe CHRD Self Test"
                                            ToolTipService.ToolTip="Measures DWM VSync Hz and verifies 1bpp mono-XOR CreateCursor handles safely without changing your active cursor"/>
                                </Grid>
                            </Border>

                            <!-- Card 2: Hot-Swappable Configuration + Live Hardware XOR Preview -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <Grid ColumnSpacing="20">
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="*"/>
                                        <ColumnDefinition Width="210"/>
                                    </Grid.ColumnDefinitions>

                                    <StackPanel Grid.Column="0" Spacing="10">
                                        <TextBlock Text="Live Engine Configuration (Hot-Swappable While Running)" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>

                                        <Grid ColumnSpacing="10">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="86"/>
                                                <ColumnDefinition Width="*"/>
                                            </Grid.ColumnDefinitions>
                                            <TextBlock Grid.Column="0" Text="Mode:" VerticalAlignment="Center" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <ComboBox x:Name="ComboChrdMode" Grid.Column="1" HorizontalAlignment="Stretch" SelectedIndex="0" AutomationProperties.Name="CHRD Operating Mode" ToolTipService.ToolTip="Smart Daemon animates Working/Busy/Link/Help on demand; Preview modes test an animation directly on the main pointer">
                                                <ComboBoxItem Content="Smart Daemon (Working / Busy / Link / Help on Demand)"/>
                                                <ComboBoxItem Content="Live Preview: Working (Orbital Arc on Main Cursor)"/>
                                                <ComboBoxItem Content="Live Preview: Busy (Rotating + ↔ × on Main Cursor)"/>
                                                <ComboBoxItem Content="Live Preview: Link (Breathing Brackets on Main Cursor)"/>
                                                <ComboBoxItem Content="Live Preview: Help (Floating ? on Main Cursor)"/>
                                            </ComboBox>
                                        </Grid>

                                        <Grid ColumnSpacing="10">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="86"/>
                                                <ColumnDefinition Width="*"/>
                                            </Grid.ColumnDefinitions>
                                            <TextBlock Grid.Column="0" Text="Speed Tier:" VerticalAlignment="Center" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <ComboBox x:Name="ComboChrdSpeed" Grid.Column="1" HorizontalAlignment="Stretch" SelectedIndex="0" AutomationProperties.Name="CHRD Speed Comparison Tier" ToolTipService.ToolTip="Compare your monitor's native VSync (144/240/360 FPS) live against 60 FPS .ani max and 20 FPS Windows Aero">
                                                <ComboBoxItem Content="Native DWM VSync (Monitor Max Hz — 144/240/360+ FPS)"/>
                                                <ComboBoxItem Content="60 FPS (Compare Native .ani Ceiling)"/>
                                                <ComboBoxItem Content="20 FPS (Compare Stock Windows Aero)"/>
                                            </ComboBox>
                                        </Grid>

                                        <Grid ColumnSpacing="10">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="86"/>
                                                <ColumnDefinition Width="*"/>
                                            </Grid.ColumnDefinitions>
                                            <TextBlock Grid.Column="0" Text="Cursor Size:" VerticalAlignment="Center" FontSize="12.5" Foreground="{ThemeResource TextFillColorSecondaryBrush}"/>
                                            <ComboBox x:Name="ComboChrdSize" Grid.Column="1" HorizontalAlignment="Stretch" SelectedIndex="0" AutomationProperties.Name="CHRD Cursor Pixel Size" ToolTipService.ToolTip="Auto matches your Windows DPI &amp; CursorBaseSize, or pick an explicit pixel size (32–128 px)">
                                                <ComboBoxItem Content="Auto (Match Windows DPI &amp; CursorBaseSize)"/>
                                                <ComboBoxItem Content="32 × 32 px"/>
                                                <ComboBoxItem Content="48 × 48 px"/>
                                                <ComboBoxItem Content="64 × 64 px"/>
                                                <ComboBoxItem Content="96 × 96 px"/>
                                                <ComboBoxItem Content="128 × 128 px"/>
                                            </ComboBox>
                                        </Grid>

                                        <CheckBox x:Name="ChkChrdOutline" Content="Outlined XOR Style (add 1px crisp black border for mid-gray legibility)" AutomationProperties.Name="Toggle CHRD Outlined XOR Style" ToolTipService.ToolTip="Switches between Pure 1bpp Hardware XOR and 1px Black-Outlined Hardware XOR"/>
                                    </StackPanel>

                                    <!-- Live In-App Hardware XOR Simulation Canvas -->
                                    <Border Grid.Column="1" Background="{ThemeResource WchPreviewFrameBg}" BorderBrush="{ThemeResource WchPreviewFrameStroke}" BorderThickness="1" CornerRadius="10" Padding="10" VerticalAlignment="Center">
                                        <StackPanel Spacing="6" HorizontalAlignment="Center">
                                            <TextBlock Text="HARDWARE XOR PREVIEW" FontSize="10" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorSecondaryBrush}" HorizontalAlignment="Center"/>
                                            <Image x:Name="ChrdPreviewImg" Width="148" Height="148" Stretch="Uniform" AutomationProperties.Name="Live CHRD Hardware XOR Cursor Preview"/>
                                            <TextBlock x:Name="ChrdPreviewCaption" Text="Dark | Light XOR Split" FontSize="11" Foreground="{ThemeResource TextFillColorSecondaryBrush}" HorizontalAlignment="Center"/>
                                        </StackPanel>
                                    </Border>
                                </Grid>
                            </Border>

                            <!-- Card 3: Diagnostics & Self-Test Readout -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="8">
                                    <TextBlock Text="CHRD Diagnostics &amp; Self-Test Output" FontSize="14.5" FontWeight="SemiBold" Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                    <Border Background="{ThemeResource WchSubtleBoxBrush}" CornerRadius="8" Padding="12,10">
                                        <TextBlock x:Name="TxtChrdDetails"
                                                   Text="Click 'Run Self-Test' to verify DWM VSync Hz and Win32 1bpp mono-XOR HCURSOR baking safely without touching your active cursor, or click 'Start CHRD Engine' to activate Smart Daemon."
                                                   FontFamily="Cascadia Mono, Consolas"
                                                   FontSize="12"
                                                   TextWrapping="Wrap"
                                                   Foreground="{ThemeResource TextFillColorPrimaryBrush}"/>
                                    </Border>
                                </StackPanel>
                            </Border>
                        </StackPanel>
                    </ScrollViewer>
                </Grid>
            </Border>

            <!-- Floating GPU-Animated Toast Banner as Sibling of ContentLayer for Composition ThemeShadow! -->
            <Border x:Name="ToastBanner"
                    HorizontalAlignment="Right"
                    VerticalAlignment="Bottom"
                    Margin="0,0,20,18"
                    Background="{ThemeResource WchToastBgBrush}"
                    BorderBrush="{ThemeResource WchBadgeBorderBrush}"
                    BorderThickness="1"
                    CornerRadius="10"
                    Padding="14,9"
                    Opacity="0"
                    IsHitTestVisible="False">
                <Border.Shadow>
                    <ThemeShadow/>
                </Border.Shadow>
                <Border.TranslationTransition>
                    <Vector3Transition Duration="0:0:0.28"/>
                </Border.TranslationTransition>
                <Border.OpacityTransition>
                    <ScalarTransition Duration="0:0:0.24"/>
                </Border.OpacityTransition>
                <StackPanel Orientation="Horizontal" Spacing="8">
                    <Border Width="6" Height="6" CornerRadius="3" Background="{ThemeResource AccentFillColorDefaultBrush}" VerticalAlignment="Center"/>
                    <TextBlock x:Name="ToastText" Text="Applied!" FontSize="12.5" Foreground="{ThemeResource WchToastFgBrush}" FontWeight="SemiBold"/>
                </StackPanel>
            </Border>
        </Grid>
    </Grid>
</Grid>
"##;
