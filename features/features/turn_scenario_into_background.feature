Feature: Turn a scenario into the background
  People allowed to write in a project turn the first scenario of a draft feature into its
  background, as long as it has no placeholder. A background has no title.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And "Sign up" has the scenario "Signing in"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"

  Scenario: Turning the first scenario into the background
    Given I am signed in as Alice
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then the answer contains:
      | scenarios' type  | background, regular |
      | scenarios' title | , Signing in        |

  Scenario: Only the first scenario can become the background
    Given I am signed in as Alice
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then it fails because the scenario cannot become the background

  Scenario: A feature has only one background
    Given the scenario "Signing up" of "Sign up" is the background
    And I am signed in as Alice
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the scenario cannot become the background

  Scenario: A scenario with placeholders cannot become the background
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | placeholder   | username                           |
    And I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the scenario cannot become the background

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to turn the scenario into background with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the project is archived
