#include <brisk/core/Text.hpp>
#include <brisk/graphics/Palette.hpp>
#include <brisk/gui/Component.hpp>
#include <brisk/gui/GuiApplication.hpp>
#include <brisk/widgets/Widgets.hpp>

namespace Brisk {

class SliderDemo final : public Component {
public:
    using Component::Component;

    Rc<Widget> build() final {
        return rcnew VLayout{
            stylesheet = Graphene::stylesheet(),
            Graphene::darkColors(),
            alignItems = Align::Stretch,
            minWidth = 420_px,
            padding = 1_em,
            gapRow = 1_em,
            rcnew Text{ "Brisk slider demo"_Text },
            rcnew HLayout{
                rcnew Slider{
                    value = Value{ &m_level },
                    minimum = 0.f,
                    maximum = 100.f,
                    width = 250_px,
                    hintFormatter = "x={:.1f}",
                    borderColor = 0x00e1f6_rgb,
                },
                gapColumn = 10_px,
                rcnew Text{
                    text = Value{ &m_level }.transform([](float v) {
                        return fmt::format("Value: {:.1f}", v);
                    }),
                },
            },
            rcnew HLayout{
                rcnew Button{
                    "Reset to 50"_Text,
                    onClick = lifetime() | [this]() {
                        m_level = 50.f;
                        bindings->notify(&m_level);
                    },
                },
                rcnew Button{
                    "Set to 75"_Text,
                    onClick = lifetime() | [this]() {
                        m_level = 75.f;
                        bindings->notify(&m_level);
                    },
                },
            },
        };
    }

    void configureWindow(Rc<GuiWindow> window) final {
        window->setTitle("Brisk Slider Demo"_tr);
        window->setStyle(WindowStyle::None);
        window->windowFit = WindowFit::FixedSize;
    }

    float m_level = 50.f;
};

} // namespace Brisk

using namespace Brisk;

int briskMain() {
    GuiApplication application;
    return application.run(createComponent<SliderDemo>());
}
