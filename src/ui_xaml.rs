//! Fluent Windows 11 WinUI 3 XAML markup loaded at runtime via `XamlReader::Load`.
//!
//! Uses authentic WinUI 3 ThemeResources (adapting automatically to Windows 11 Light/Dark + Accent),
//! native GPU-accelerated `Vector3Transition` & `ScalarTransition` Composition animations,
//! custom TitleBar, sliding nav indicator pill, and 4 focused cursor-tuning pages.

pub const MAIN_XAML: &str = r##"
<Grid xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
      xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
      x:Name="RootGrid"
      Background="Transparent">

    <Grid.RowDefinitions>
        <RowDefinition Height="48"/>
        <RowDefinition Height="*"/>
    </Grid.RowDefinitions>

    <!-- Custom Windows 11 Title Bar -->
    <Grid x:Name="AppTitleBar" Grid.Row="0" Background="Transparent" Padding="16,0,140,0">
        <StackPanel Orientation="Horizontal" Spacing="10" VerticalAlignment="Center">
            <Image x:Name="TitleBarIcon" Width="20" Height="20" Stretch="Uniform"/>
            <TextBlock Text="WCH" FontSize="13" FontWeight="SemiBold" VerticalAlignment="Center"/>
            <TextBlock Text="Windows Cursor Helper" FontSize="12" Opacity="0.62" VerticalAlignment="Center"/>
            <Border Background="#2238BDF8" BorderBrush="#5538BDF8" BorderThickness="1" CornerRadius="10" Padding="8,2" VerticalAlignment="Center" Margin="6,0,0,0">
                <TextBlock x:Name="TitleSchemePill" Text="Loading..." FontSize="11" Foreground="#7DD3FC" FontWeight="SemiBold"/>
            </Border>
        </StackPanel>
    </Grid>

    <!-- Main Body: Animated Left Navigation Rail + Content Stage -->
    <Grid Grid.Row="1">
        <Grid.ColumnDefinitions>
            <ColumnDefinition Width="228"/>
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
                        Width="4" Height="24"
                        CornerRadius="2"
                        Background="#38BDF8"
                        HorizontalAlignment="Left"
                        VerticalAlignment="Top"
                        Margin="4,10,0,0">
                    <Border.TranslationTransition>
                        <Vector3Transition Duration="0:0:0.28"/>
                    </Border.TranslationTransition>
                </Border>

                <StackPanel Spacing="6">
                    <Button x:Name="NavBtn0" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="#18FFFFFF" BorderThickness="0">
                        <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                            <FontIcon Glyph="&#xE8B0;" FontSize="15"/>
                            <TextBlock Text="Pointer &amp; Precision" FontSize="13.5" FontWeight="SemiBold"/>
                        </StackPanel>
                    </Button>
                    <Button x:Name="NavBtn1" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0">
                        <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                            <FontIcon Glyph="&#xE790;" FontSize="15"/>
                            <TextBlock Text="Effects &amp; X-Mouse" FontSize="13.5"/>
                        </StackPanel>
                    </Button>
                    <Button x:Name="NavBtn2" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0">
                        <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                            <FontIcon Glyph="&#xE8B7;" FontSize="15"/>
                            <TextBlock Text="Schemes &amp; 17 Slots" FontSize="13.5"/>
                        </StackPanel>
                    </Button>
                    <Button x:Name="NavBtn3" UseSystemFocusVisuals="False" HorizontalAlignment="Stretch" HorizontalContentAlignment="Left" Height="44" Padding="16,0,12,0" CornerRadius="8" Background="Transparent" BorderThickness="0">
                        <StackPanel Orientation="Horizontal" Spacing="12" VerticalAlignment="Center">
                            <FontIcon Glyph="&#xE943;" FontSize="15"/>
                            <TextBlock Text=".cur / .ani FPS Lab" FontSize="13.5"/>
                        </StackPanel>
                    </Button>
                </StackPanel>
            </Grid>

            <!-- Live Animated Active Cursor Telemetry Card in Sidebar -->
            <Border Grid.Row="2"
                    Background="{ThemeResource CardBackgroundFillColorDefaultBrush}"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    CornerRadius="12"
                    Padding="12">
                <StackPanel Spacing="10">
                    <Grid>
                        <TextBlock Text="LIVE POINTER" FontSize="10.5" FontWeight="SemiBold" Opacity="0.6" VerticalAlignment="Center"/>
                        <Border x:Name="LiveDot" Width="8" Height="8" CornerRadius="4" Background="#38BDF8" HorizontalAlignment="Right" VerticalAlignment="Center">
                            <Border.OpacityTransition>
                                <ScalarTransition Duration="0:0:0.45"/>
                            </Border.OpacityTransition>
                        </Border>
                    </Grid>
                    <Border CornerRadius="8" BorderThickness="1" BorderBrush="#26FFFFFF" HorizontalAlignment="Center" Width="176" Height="84" Background="#12151E">
                        <Grid>
                            <Grid.ColumnDefinitions>
                                <ColumnDefinition Width="*"/>
                                <ColumnDefinition Width="*"/>
                            </Grid.ColumnDefinitions>
                            <Image x:Name="LiveArrowPreview" Grid.Column="0" Width="76" Height="76" Stretch="Uniform"/>
                            <Image x:Name="LiveBusyPreview" Grid.Column="1" Width="76" Height="76" Stretch="Uniform"/>
                        </Grid>
                    </Border>
                    <TextBlock x:Name="LiveStatsText" Text="Size: 32px · Speed: 10/20 (1.00x)" FontSize="11.5" Opacity="0.78" HorizontalAlignment="Center" TextWrapping="Wrap" TextAlignment="Center"/>
                    <Grid ColumnSpacing="6">
                        <Grid.ColumnDefinitions>
                            <ColumnDefinition Width="*"/>
                            <ColumnDefinition Width="*"/>
                        </Grid.ColumnDefinitions>
                        <Button x:Name="BtnRefreshSys" Grid.Column="0" Content="Reload" HorizontalAlignment="Stretch" FontSize="11.5" Padding="6,5" CornerRadius="6"/>
                        <Button x:Name="BtnResetAll" Grid.Column="1" Content="Reset All" HorizontalAlignment="Stretch" FontSize="11.5" Padding="6,5" CornerRadius="6"/>
                    </Grid>
                </StackPanel>
            </Border>
        </Grid>

        <!-- Main Scrollable Content Host + Animated Toast Overlay -->
        <Grid Grid.Column="1" Margin="4,0,16,16">
            <Border Background="{ThemeResource LayerFillColorDefaultBrush}"
                    BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}"
                    BorderThickness="1"
                    CornerRadius="12">
                <Grid>
                    <!-- ==================== PAGE 0: POINTER & PRECISION ==================== -->
                    <ScrollViewer x:Name="Page0" VerticalScrollBarVisibility="Auto" Padding="24,20,24,24">
                        <ScrollViewer.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.32"/>
                        </ScrollViewer.TranslationTransition>
                        <ScrollViewer.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </ScrollViewer.OpacityTransition>

                        <StackPanel Spacing="14">
                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Pointer &amp; Precision Tweaks" FontSize="24" FontWeight="SemiBold"/>
                                <TextBlock Text="Granular pixel sizing, true 1:1 mouse gain, acceleration curves, hover &amp; double-click tolerances hidden from Windows Settings." FontSize="13" Opacity="0.68" TextWrapping="Wrap"/>
                            </StackPanel>

                            <!-- Card: Exact Pixel Cursor Base Size (16..256 px) -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <Grid>
                                        <StackPanel Spacing="2">
                                            <TextBlock Text="Exact Cursor Base Size (16–256 px)" FontSize="14.5" FontWeight="SemiBold"/>
                                            <TextBlock Text="Windows Settings locks you to coarse 16px jumps starting at 32px. Set any exact pixel size down to 16px." FontSize="12" Opacity="0.65"/>
                                        </StackPanel>
                                        <Border Background="#2038BDF8" CornerRadius="6" Padding="10,4" HorizontalAlignment="Right" VerticalAlignment="Center">
                                            <TextBlock x:Name="ValCursorSize" Text="32 px" FontSize="13" FontWeight="SemiBold" Foreground="#7DD3FC"/>
                                        </Border>
                                    </Grid>
                                    <Slider x:Name="SliderCursorSize" Minimum="16" Maximum="256" StepFrequency="1" Value="32"/>
                                    <StackPanel Orientation="Horizontal" Spacing="8">
                                        <Button x:Name="BtnSize24" Content="24 px (Mini)" Padding="10,4" CornerRadius="6" FontSize="12"/>
                                        <Button x:Name="BtnSize32" Content="32 px (Default)" Padding="10,4" CornerRadius="6" FontSize="12"/>
                                        <Button x:Name="BtnSize48" Content="48 px (1.5x)" Padding="10,4" CornerRadius="6" FontSize="12"/>
                                        <Button x:Name="BtnSize64" Content="64 px (2x HD)" Padding="10,4" CornerRadius="6" FontSize="12"/>
                                        <Button x:Name="BtnSize96" Content="96 px (3x)" Padding="10,4" CornerRadius="6" FontSize="12"/>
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
                                                <TextBlock Text="Pointer Speed &amp; True 1:1 Gain" FontSize="14.5" FontWeight="SemiBold"/>
                                                <TextBlock Text="10/20 (classic 6/11) = exact 1.000x pixel-for-pixel movement." FontSize="12" Opacity="0.65" TextWrapping="Wrap"/>
                                            </StackPanel>
                                            <Border Grid.Column="1" Background="#2038BDF8" CornerRadius="6" Padding="10,4" VerticalAlignment="Center">
                                                <TextBlock x:Name="ValMouseSpeed" Text="10/20 · 1.000x" FontSize="13" FontWeight="SemiBold" Foreground="#7DD3FC"/>
                                            </Border>
                                        </Grid>
                                        <Slider x:Name="SliderMouseSpeed" Minimum="1" Maximum="20" StepFrequency="1" Value="10"/>

                                        <Grid Margin="0,4,0,0">
                                            <CheckBox x:Name="ChkEnhancePrecision" Content="Enhance Pointer Precision (OS Acceleration)"/>
                                            <Button x:Name="BtnRaw1to1" Content="Set Raw 1:1 (No Accel)" HorizontalAlignment="Right" Padding="10,5" CornerRadius="6" FontSize="12"/>
                                        </Grid>

                                        <Grid ColumnSpacing="10" Margin="0,2,0,0">
                                            <Grid.ColumnDefinitions>
                                                <ColumnDefinition Width="Auto"/>
                                                <ColumnDefinition Width="*"/>
                                            </Grid.ColumnDefinitions>
                                            <TextBlock Grid.Column="0" Text="SmoothMouse Curve:" VerticalAlignment="Center" FontSize="12.5" Opacity="0.8"/>
                                            <ComboBox x:Name="ComboCurve" Grid.Column="1" HorizontalAlignment="Stretch" SelectedIndex="0">
                                                <ComboBoxItem Content="Windows Default (Ballistic Accel)"/>
                                                <ComboBoxItem Content="MarkC-Style Linear 1:1 (Zero Accel Curve)"/>
                                                <ComboBoxItem Content="Precision Low-Sens (Micro-Aim)"/>
                                                <ComboBoxItem Content="Fast Flick (High Velocity Boost)"/>
                                            </ComboBox>
                                        </Grid>
                                    </StackPanel>

                                    <!-- Live Animated Acceleration Curve Graph -->
                                    <Border Grid.Column="1" Background="#12151E" BorderBrush="#26FFFFFF" BorderThickness="1" CornerRadius="10" Padding="8">
                                        <StackPanel Spacing="4">
                                            <TextBlock Text="SMOOTHMOUSE X → Y CURVE" FontSize="10" FontWeight="SemiBold" Opacity="0.6" HorizontalAlignment="Center"/>
                                            <Image x:Name="CurveCanvasImg" Width="240" Height="138" Stretch="Uniform"/>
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

                                <!-- Hover Dwell (Completely Hidden in Windows Settings!) -->
                                <Border Grid.Column="0" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <StackPanel Spacing="2">
                                            <TextBlock Text="Hover Activation (Hidden SPI)" FontSize="14.5" FontWeight="SemiBold"/>
                                            <TextBlock Text="Tooltip &amp; taskbar preview delay + box radius." FontSize="12" Opacity="0.65"/>
                                        </StackPanel>
                                        <Grid>
                                            <TextBlock Text="Hover Delay" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValHoverTime" Text="400 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderHoverTime" Minimum="50" Maximum="1500" StepFrequency="10" Value="400"/>
                                        <Grid>
                                            <TextBlock Text="Hover Box Size (W × H)" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValHoverBox" Text="4 × 4 px" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderHoverBox" Minimum="1" Maximum="32" StepFrequency="1" Value="4"/>
                                    </StackPanel>
                                </Border>

                                <!-- Double-Click Exact ms & Box Tolerance -->
                                <Border Grid.Column="1" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <StackPanel Spacing="2">
                                            <TextBlock Text="Double-Click Exact Timing &amp; Box" FontSize="14.5" FontWeight="SemiBold"/>
                                            <TextBlock Text="Exact millisecond window &amp; max drift distance." FontSize="12" Opacity="0.65"/>
                                        </StackPanel>
                                        <Grid>
                                            <TextBlock Text="Interval" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValDblClickTime" Text="500 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderDblClickTime" Minimum="100" Maximum="900" StepFrequency="10" Value="500"/>
                                        <Grid>
                                            <TextBlock Text="Tolerance Box (W × H)" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValDblClickBox" Text="4 × 4 px" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderDblClickBox" Minimum="1" Maximum="32" StepFrequency="1" Value="4"/>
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
                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Effects, Visibility &amp; X-Mouse" FontSize="24" FontWeight="SemiBold"/>
                                <TextBlock Text="Unlock extended trails (up to 15), Linux-style Focus-Follows-Mouse, exact ClickLock timing, and hidden scroll/touch tweaks." FontSize="13" Opacity="0.68" TextWrapping="Wrap"/>
                            </StackPanel>

                            <!-- Visual Effects Grid -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="12">
                                    <TextBlock Text="Visual &amp; Pointer Ergonomics" FontSize="14.5" FontWeight="SemiBold"/>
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
                                        <CheckBox x:Name="ChkShadow" Grid.Row="0" Grid.Column="0" Content="Pointer Drop Shadow (SPI_SETCURSORSHADOW)"/>
                                        <CheckBox x:Name="ChkSonar" Grid.Row="0" Grid.Column="1" Content="Ctrl-Key Sonar Ping (Locate Pointer)"/>
                                        <CheckBox x:Name="ChkVanish" Grid.Row="1" Grid.Column="0" Content="Hide Pointer While Typing"/>
                                        <CheckBox x:Name="ChkSnapTo" Grid.Row="1" Grid.Column="1" Content="Snap To Default Dialog Button"/>
                                        <CheckBox x:Name="ChkContactViz" Grid.Row="2" Grid.Column="0" Content="Touch Contact Visualization"/>
                                        <CheckBox x:Name="ChkGestureViz" Grid.Row="2" Grid.Column="1" Content="Pen &amp; Touch Gesture Feedback"/>
                                    </Grid>

                                    <Grid Margin="0,4,0,0">
                                        <TextBlock Text="Extended Pointer Trails (0 = Off, 2–15 — Windows UI stops at 7!)" FontSize="12.5" Opacity="0.8"/>
                                        <TextBlock x:Name="ValTrails" Text="Off (0)" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                    </Grid>
                                    <Slider x:Name="SliderTrails" Minimum="0" Maximum="15" StepFrequency="1" Value="0"/>
                                </StackPanel>
                            </Border>

                            <!-- X-Mouse Focus-Follows-Mouse (Completely Hidden in Windows!) -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <StackPanel Spacing="2">
                                        <TextBlock Text="X-Mouse Focus-Follows-Mouse (Hidden Win32 Feature)" FontSize="14.5" FontWeight="SemiBold"/>
                                        <TextBlock Text="Automatically focus windows simply by hovering over them — loved by tiling WM &amp; multi-monitor power users." FontSize="12" Opacity="0.65" TextWrapping="Wrap"/>
                                    </StackPanel>
                                    <StackPanel Orientation="Horizontal" Spacing="24">
                                        <CheckBox x:Name="ChkXMouseTrack" Content="Enable Focus-Follows-Mouse"/>
                                        <CheckBox x:Name="ChkXMouseRaise" Content="Auto-Raise Focused Window to Front"/>
                                    </StackPanel>
                                    <Grid>
                                        <TextBlock Text="Focus Activation Delay" FontSize="12.5" Opacity="0.8"/>
                                        <TextBlock x:Name="ValXMouseDelay" Text="0 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                    </Grid>
                                    <Slider x:Name="SliderXMouseDelay" Minimum="0" Maximum="1000" StepFrequency="25" Value="0"/>
                                </StackPanel>
                            </Border>

                            <!-- ClickLock + Hidden Scroll Chars -->
                            <Grid ColumnSpacing="14">
                                <Grid.ColumnDefinitions>
                                    <ColumnDefinition Width="*"/>
                                    <ColumnDefinition Width="*"/>
                                </Grid.ColumnDefinitions>

                                <Border Grid.Column="0" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <TextBlock Text="ClickLock Exact Duration" FontSize="14.5" FontWeight="SemiBold"/>
                                        <CheckBox x:Name="ChkClickLock" Content="Enable ClickLock (Drag without holding)"/>
                                        <Grid>
                                            <TextBlock Text="Hold Time" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValClickLockMs" Text="1200 ms" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderClickLockMs" Minimum="200" Maximum="2500" StepFrequency="50" Value="1200"/>
                                    </StackPanel>
                                </Border>

                                <Border Grid.Column="1" Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                    <StackPanel Spacing="10">
                                        <TextBlock Text="Wheel Scroll Lines &amp; Horizontal Tilt" FontSize="14.5" FontWeight="SemiBold"/>
                                        <Grid>
                                            <TextBlock Text="Vertical Lines per Notch" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValScrollLines" Text="3 lines" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderScrollLines" Minimum="1" Maximum="20" StepFrequency="1" Value="3"/>
                                        <Grid>
                                            <TextBlock Text="Horizontal Tilt Chars (Hidden)" FontSize="12.5" Opacity="0.8"/>
                                            <TextBlock x:Name="ValScrollChars" Text="3 chars" FontSize="12.5" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right"/>
                                        </Grid>
                                        <Slider x:Name="SliderScrollChars" Minimum="1" Maximum="20" StepFrequency="1" Value="3"/>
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
                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text="Cursor Schemes &amp; 17-Slot Manager" FontSize="24" FontWeight="SemiBold"/>
                                <TextBlock Text="Switch schemes instantly, one-click import any cursor pack folder (no Admin/UAC), or replace individual slots." FontSize="13" Opacity="0.68" TextWrapping="Wrap"/>
                            </StackPanel>

                            <!-- Scheme Selector Bar -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="10">
                                    <TextBlock Text="Installed Windows Cursor Schemes" FontSize="14.5" FontWeight="SemiBold"/>
                                    <Grid ColumnSpacing="10">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="Auto"/>
                                            <ColumnDefinition Width="Auto"/>
                                            <ColumnDefinition Width="Auto"/>
                                        </Grid.ColumnDefinitions>
                                        <ComboBox x:Name="ComboSchemes" Grid.Column="0" HorizontalAlignment="Stretch"/>
                                        <Button x:Name="BtnApplyScheme" Grid.Column="1" Content="Apply Scheme" Padding="14,6" CornerRadius="6"/>
                                        <Button x:Name="BtnImportFolder" Grid.Column="2" Content="Import Pack Folder..." Padding="14,6" CornerRadius="6"/>
                                        <Button x:Name="BtnRestoreDefaultScheme" Grid.Column="3" Content="Windows Default" Padding="12,6" CornerRadius="6"/>
                                    </Grid>
                                </StackPanel>
                            </Border>

                            <!-- Single-Slot Inspector & Replacer -->
                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <StackPanel Spacing="12">
                                    <Grid>
                                        <TextBlock Text="Active 17 Cursor Slots (Live Light | Dark Preview)" FontSize="14.5" FontWeight="SemiBold"/>
                                        <TextBlock Text="Select a role to inspect or swap its .cur/.ani" FontSize="12" Opacity="0.6" HorizontalAlignment="Right" VerticalAlignment="Center"/>
                                    </Grid>

                                    <Grid ColumnSpacing="16">
                                        <Grid.ColumnDefinitions>
                                            <ColumnDefinition Width="*"/>
                                            <ColumnDefinition Width="220"/>
                                        </Grid.ColumnDefinitions>

                                        <StackPanel Grid.Column="0" Spacing="10">
                                            <ComboBox x:Name="ComboSlotRole" HorizontalAlignment="Stretch"/>
                                            <Border Background="#14FFFFFF" CornerRadius="6" Padding="10,8">
                                                <TextBlock x:Name="TxtSlotPath" Text="(System Default)" FontSize="12" FontFamily="Cascadia Mono, Consolas" TextWrapping="Wrap" Opacity="0.85"/>
                                            </Border>
                                            <StackPanel Orientation="Horizontal" Spacing="8">
                                                <Button x:Name="BtnReplaceSlot" Content="Browse .cur / .ani..." Padding="12,6" CornerRadius="6"/>
                                                <Button x:Name="BtnInspectSlotInLab" Content="Open in .ani Lab" Padding="12,6" CornerRadius="6"/>
                                                <Button x:Name="BtnClearSlot" Content="Reset Slot" Padding="12,6" CornerRadius="6"/>
                                            </StackPanel>
                                        </StackPanel>

                                        <Border Grid.Column="1" Background="#12151E" BorderBrush="#26FFFFFF" BorderThickness="1" CornerRadius="10" Padding="10" HorizontalAlignment="Stretch">
                                            <StackPanel Spacing="6" HorizontalAlignment="Center">
                                                <Image x:Name="SlotPreviewImg" Width="116" Height="116" Stretch="Uniform"/>
                                                <TextBlock x:Name="SlotPreviewLabel" Text="Normal Select" FontSize="12" FontWeight="SemiBold" HorizontalAlignment="Center"/>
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
                            <StackPanel Spacing="2" Margin="0,0,0,4">
                                <TextBlock Text=".cur / .ani Binary Inspector &amp; FPS Patcher" FontSize="24" FontWeight="SemiBold"/>
                                <TextBlock Text="Decode embedded DPI bitmaps, hotspots, 1bpp XOR vs 32bpp RGBA formats, and patch any .ani file's JifRate up to 60 FPS." FontSize="13" Opacity="0.68" TextWrapping="Wrap"/>
                            </StackPanel>

                            <Border Background="{ThemeResource CardBackgroundFillColorDefaultBrush}" BorderBrush="{ThemeResource CardStrokeColorDefaultBrush}" BorderThickness="1" CornerRadius="10" Padding="18,14">
                                <Grid ColumnSpacing="18">
                                    <Grid.ColumnDefinitions>
                                        <ColumnDefinition Width="170"/>
                                        <ColumnDefinition Width="*"/>
                                    </Grid.ColumnDefinitions>

                                    <Border Grid.Column="0" Background="#12151E" BorderBrush="#26FFFFFF" BorderThickness="1" CornerRadius="10" Padding="10" VerticalAlignment="Top">
                                        <StackPanel Spacing="8" HorizontalAlignment="Center">
                                            <Image x:Name="LabPreviewImg" Width="136" Height="136" Stretch="Uniform"/>
                                            <TextBlock x:Name="LabFormatBadge" Text="No file loaded" FontSize="11.5" Foreground="#7DD3FC" FontWeight="SemiBold" HorizontalAlignment="Center"/>
                                        </StackPanel>
                                    </Border>

                                    <StackPanel Grid.Column="1" Spacing="10">
                                        <StackPanel Orientation="Horizontal" Spacing="8">
                                            <Button x:Name="BtnLabPickFile" Content="Open .cur / .ani File..." Padding="14,6" CornerRadius="6"/>
                                            <Button x:Name="BtnLabLoadActiveBusy" Content="Inspect Active Busy" Padding="12,6" CornerRadius="6"/>
                                            <Button x:Name="BtnLabLoadActiveWorking" Content="Inspect Active Working" Padding="12,6" CornerRadius="6"/>
                                        </StackPanel>

                                        <Border Background="#14FFFFFF" CornerRadius="8" Padding="12,10">
                                            <TextBlock x:Name="TxtLabDetails"
                                                       Text="Pick any .cur or .ani file to inspect embedded DPI sizes, hotspots, format (1bpp Hardware XOR vs 32-bit RGBA PNG/DIB), frame count, and JifRate."
                                                       FontFamily="Cascadia Mono, Consolas"
                                                       FontSize="12"
                                                       TextWrapping="Wrap"
                                                       Opacity="0.9"/>
                                        </Border>

                                        <!-- .ani JifRate Patcher -->
                                        <Border Background="#1638BDF8" BorderBrush="#4438BDF8" BorderThickness="1" CornerRadius="8" Padding="12,10">
                                            <StackPanel Spacing="8">
                                                <Grid>
                                                    <TextBlock Text=".ani JifRate / FPS Speed Patcher" FontSize="13.5" FontWeight="SemiBold"/>
                                                    <TextBlock x:Name="ValPatchJif" Text="JifRate = 1 (60.0 FPS — Native Max)" FontSize="12" FontWeight="SemiBold" Foreground="#7DD3FC" HorizontalAlignment="Right" VerticalAlignment="Center"/>
                                                </Grid>
                                                <Slider x:Name="SliderPatchJif" Minimum="1" Maximum="10" StepFrequency="1" Value="1"/>
                                                <Button x:Name="BtnLabPatchSave" Content="Save Speed-Patched .ani Copy..." Padding="14,6" CornerRadius="6"/>
                                            </StackPanel>
                                        </Border>
                                    </StackPanel>
                                </Grid>
                            </Border>
                        </StackPanel>
                    </ScrollViewer>

                    <!-- Floating GPU-Animated Toast Banner -->
                    <Border x:Name="ToastBanner"
                            HorizontalAlignment="Right"
                            VerticalAlignment="Bottom"
                            Margin="0,0,20,18"
                            Background="#E6141A26"
                            BorderBrush="#6638BDF8"
                            BorderThickness="1"
                            CornerRadius="10"
                            Padding="14,9"
                            Opacity="0"
                            IsHitTestVisible="False">
                        <Border.TranslationTransition>
                            <Vector3Transition Duration="0:0:0.28"/>
                        </Border.TranslationTransition>
                        <Border.OpacityTransition>
                            <ScalarTransition Duration="0:0:0.24"/>
                        </Border.OpacityTransition>
                        <StackPanel Orientation="Horizontal" Spacing="8">
                            <Border Width="6" Height="6" CornerRadius="3" Background="#38BDF8" VerticalAlignment="Center"/>
                            <TextBlock x:Name="ToastText" Text="Applied!" FontSize="12.5" Foreground="#F0F6FC" FontWeight="SemiBold"/>
                        </StackPanel>
                    </Border>
                </Grid>
            </Border>
        </Grid>
    </Grid>
</Grid>
"##;
