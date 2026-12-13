Feature: Turn the background into a scenario
  People allowed to write in a project turn the background of a draft feature back into a
  scenario, titled "Scenario title".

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
    And the scenario "Signing up" of "Sign up" is the background

  Scenario: Turning the background into a scenario
    Given I am signed in as Alice
    When I want to turn the background into scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then the answer contains:
      | scenarios' type | regular, regular           |
      | scenarios       | Scenario title, Signing in |

  Scenario: Only the background can be turned into a scenario
    Given I am signed in as Alice
    When I want to turn the background into scenario with:
      | feature  | Sign up    |
      | scenario | Signing in |
    Then it fails because the scenario is not a background

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to turn the background into scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to turn the background into scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to turn the background into scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the project is archived
